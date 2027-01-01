//! Anthropic Messages API, streamed as SSE.
use crate::common::*;
use crate::gemini::KeySource;
use aone_chat::gateway::{ModelProvider, ModelRequest, ToolExchange, ToolSpec, TurnOutput};
use aone_chat::retry::ProviderError;
use aone_chat::route::{Route, ThinkingEffort};
use serde_json::{json, Value};
use std::io::BufReader;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

const MAX_TOKENS: u32 = 4096;

pub struct AnthropicProvider {
    base_url: String,
    keys: Arc<dyn KeySource>,
}

impl AnthropicProvider {
    pub fn new(base_url: &str, keys: Arc<dyn KeySource>) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            keys,
        }
    }
}

fn anthropic_effort_level(model: &str, effort: ThinkingEffort) -> Option<&'static str> {
    let model = model.rsplit('/').next().unwrap_or(model).to_ascii_lowercase();
    let supports_effort = [
        "claude-opus-5-6",
        "claude-opus-5-5",
        "claude-opus-5",
        "claude-sonnet-5-6",
        "claude-sonnet-5-5",
        "claude-sonnet-5",
        "claude-haiku-5-5",
        "claude-fable-5-2",
        "claude-fable-5-1",
        "claude-fable-5",
        "claude-mythos-5-2",
        "claude-mythos-5-1",
        "claude-mythos-5",
        "claude-opus-4-8",
        "claude-opus-4-7",
        "claude-opus-4-6",
        "claude-sonnet-4-6",
    ]
    .iter()
    .any(|prefix| model == *prefix || model.starts_with(&format!("{prefix}-")));
    // Claude 4.6 supports max but not xhigh; this adapter exposes only xhigh as its
    // deepest choice, so those two 4.6 families must stop at high.
    let supports_xhigh = !model.starts_with("claude-opus-4-6")
        && !model.starts_with("claude-sonnet-4-6");
    if !supports_effort
        || effort == ThinkingEffort::Minimal
        || (effort == ThinkingEffort::XHigh && !supports_xhigh)
    {
        return None;
    }
    Some(effort.as_str())
}

impl ModelProvider for AnthropicProvider {
    fn stream(
        &self,
        route: &Route,
        q: &ModelRequest,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(&str),
    ) -> Result<String, ProviderError> {
        self.stream_turn(route, q, &[], &[], cancel, emit)
            .map(|o| o.text)
    }

    fn stream_turn(
        &self,
        route: &Route,
        q: &ModelRequest,
        tools: &[ToolSpec],
        history: &[ToolExchange],
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(&str),
    ) -> Result<TurnOutput, ProviderError> {
        let key = self.keys.lease()
            .map_err(|availability| crate::gemini::missing_key_error(availability, "Anthropic"))?;
        if key.is_empty() {
            return Err(crate::gemini::missing_key_error(
                crate::credential::CredentialAvailability::NotConfigured,
                "Anthropic",
            ));
        }
        let key_text = key.as_str().map_err(|_| ProviderError::new(
            "credential_invalid_encoding",
            "stored provider credential is not valid UTF-8",
            false,
        ))?;
        let mut messages: Vec<Value> = non_empty(&q.messages)
            .filter(|m| m.role != "system")
            .map(|m| {
                let imgs = image_parts(m);
                let role = role_for(&m.role, "assistant");
                if imgs.is_empty() || role != "user" {
                    return json!({"role": role, "content": m.content});
                }
                let mut parts: Vec<Value> = imgs
                    .iter()
                    .map(|i| {
                        json!({"type": "image", "source": {
                        "type": "base64", "media_type": i.mime, "data": i.data}})
                    })
                    .collect();
                parts.push(json!({"type": "text", "text": m.content}));
                json!({"role": "user", "content": parts})
            })
            .collect();
        if !history.is_empty() {
            let uses: Vec<Value> = history
                .iter()
                .map(|h| {
                    json!({"type": "tool_use", "id": h.call.id,
                    "name": h.call.name, "input": h.call.arguments})
                })
                .collect();
            messages.push(json!({"role": "assistant", "content": uses}));
            let results: Vec<Value> = history
                .iter()
                .map(|h| {
                    json!({"type": "tool_result", "tool_use_id": h.call.id,
                    "content": h.result, "is_error": h.is_error})
                })
                .collect();
            messages.push(json!({"role": "user", "content": results}));
        }
        let mut body = json!({
            "model": route.model,
            "max_tokens": MAX_TOKENS,
            "system": q.system_prompt,
            "messages": messages,
            "stream": true,
        });
        if let Some(effort) = q
            .thinking_effort
            .and_then(|level| anthropic_effort_level(&route.model, level))
        {
            body["thinking"] = json!({"type": "adaptive"});
            body["output_config"] = json!({"effort": effort});
        }
        if !tools.is_empty() {
            body["tools"] = tools
                .iter()
                .map(|t| {
                    json!({"name": t.name, "description": t.description,
                    "input_schema": t.schema})
                })
                .collect();
        }
        let endpoint = format!("{}/v1/messages", self.base_url);
        let agent = guarded_agent(
            &endpoint,
            q.timeout.min(std::time::Duration::from_secs(5)),
            q.timeout,
            true,
            true,
            cancel,
        )?;
        let resp = agent
            .post(&endpoint)
            .set("x-api-key", key_text)
            .set("anthropic-version", "2023-06-01")
            .send_json(body)
            .map_err(map_error)?;
        let mut full = String::new();
        let mut acc = ToolAcc::default();
        let mut finished = false;
        let mut stop: Option<String> = None;
        for_each_line(BufReader::new(resp.into_reader()), cancel, |line| {
            let Some(data) = line.strip_prefix("data:") else {
                return Ok(false);
            };
            let v: Value = serde_json::from_str(data.trim()).map_err(|_| {
                ProviderError::new("bad_response", "provider sent an unreadable stream", true)
            })?;
            let index = v["index"].as_u64().unwrap_or(0) as usize;
            match v["type"].as_str() {
                Some("error") => {
                    return Err(match v["error"]["type"].as_str() {
                        Some("overloaded_error") | Some("rate_limit_error") => ProviderError::new(
                            "quota",
                            "provider quota or rate limit reached",
                            true,
                        ),
                        Some("authentication_error") | Some("permission_error") => {
                            ProviderError::new(crate::credential::KIND_REJECTED, "provider rejected the credentials", false)
                        }
                        _ => ProviderError::new("server_error", "provider failed", true),
                    })
                }
                Some("content_block_start") if v["content_block"]["type"] == "tool_use" => {
                    acc.push(
                        index,
                        v["content_block"]["id"].as_str(),
                        v["content_block"]["name"].as_str(),
                        "",
                    );
                }
                Some("content_block_delta") => {
                    if let Some(t) = v["delta"]["text"].as_str().filter(|t| !t.is_empty()) {
                        full.push_str(t);
                        emit(t);
                    }
                    if let Some(j) = v["delta"]["partial_json"].as_str() {
                        acc.push(index, None, None, j);
                    }
                }
                Some("message_delta") => {
                    if let Some(reason) = v["delta"]["stop_reason"].as_str() {
                        stop = Some(reason.to_owned());
                    }
                }
                Some("message_stop") => {
                    finished = true;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        })?;
        let calls = if cancel.load(std::sync::atomic::Ordering::SeqCst) {
            Vec::new()
        } else {
            // A dropped connection must not pass a half answer off as complete.
            if !finished {
                return Err(ProviderError::new("stream_incomplete", "provider stream ended early", true));
            }
            match stop.as_deref() {
                Some("max_tokens" | "model_context_window_exceeded") => return Err(ProviderError::new("response_truncated", "the reply hit the output limit", false)),
                Some("refusal") => return Err(ProviderError::new("blocked", "the provider refused the request", false)),
                Some("pause_turn") => return Err(ProviderError::new("response_incomplete", "the provider paused before finishing", false)),
                _ => {}
            }
            acc.finish()?
        };
        Ok(TurnOutput { text: full, calls })
    }
}


#[cfg(test)]
mod thinking_effort_tests {
    use super::anthropic_effort_level;
    use aone_chat::route::ThinkingEffort;

    #[test]
    fn effort_is_sent_only_for_models_with_adaptive_effort_support() {
        assert_eq!(
            anthropic_effort_level("claude-opus-5-6", ThinkingEffort::XHigh),
            Some("xhigh")
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-4-7", ThinkingEffort::High),
            Some("high")
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-5-6", ThinkingEffort::Minimal),
            None
        );
        assert_eq!(
            anthropic_effort_level("claude-sonnet-4-6", ThinkingEffort::XHigh),
            None
        );
        assert_eq!(
            anthropic_effort_level("claude-3-7-sonnet", ThinkingEffort::High),
            None
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-5-6", ThinkingEffort::XHigh),
            Some("xhigh")
        );
        assert_eq!(
            anthropic_effort_level("claude-haiku-5-5-20260101", ThinkingEffort::XHigh),
            Some("xhigh")
        );
        assert_eq!(
            anthropic_effort_level("claude-fable-5-2", ThinkingEffort::High),
            Some("high")
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-4-8", ThinkingEffort::XHigh),
            Some("xhigh")
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-4-6", ThinkingEffort::XHigh),
            None
        );
        assert_eq!(
            anthropic_effort_level("claude-sonnet-4-6", ThinkingEffort::High),
            Some("high")
        );
        assert_eq!(
            anthropic_effort_level("claude-opus-4-5", ThinkingEffort::High),
            None
        );
    }
}
