//! OpenAI-compatible chat completions (OpenAI, OpenRouter, custom endpoints), streamed as SSE.
use crate::common::*;
use crate::gemini::KeySource;
use aone_chat::gateway::{ModelProvider, ModelRequest, ToolExchange, ToolSpec, TurnOutput};
use aone_chat::retry::ProviderError;
use aone_chat::route::{Route, ThinkingEffort};
use serde_json::{json, Value};
use std::io::BufReader;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use zeroize::Zeroizing;

pub struct OpenAiProvider {
    base_url: String,
    keys: Arc<dyn KeySource>,
    /// Local servers (llama.cpp, LM Studio) may run without a key.
    key_required: bool,
}

impl OpenAiProvider {
    pub fn new(base_url: &str, keys: Arc<dyn KeySource>, key_required: bool) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            keys,
            key_required,
        }
    }

    fn endpoint(&self) -> String {
        if self.base_url.ends_with("/v1") {
            format!("{}/chat/completions", self.base_url)
        } else {
            format!("{}/v1/chat/completions", self.base_url)
        }
    }
}

fn openai_effort_level(
    base_url: &str,
    model: &str,
    effort: ThinkingEffort,
) -> Option<&'static str> {
    // OpenAI-compatible proxies and local servers can reject OpenAI-only parameters. Enable
    // reasoning_effort only for the official OpenAI API host and a model with a verified contract.
    let host = url::Url::parse(base_url).ok()?.host_str()?.to_ascii_lowercase();
    if host != "api.openai.com" {
        return None;
    }
    let model = model.rsplit('/').next().unwrap_or(model).to_ascii_lowercase();
    let supported_model = [
        "gpt-6.3-astra",
        "gpt-6.2-astra",
        "gpt-6.2-sol",
        "gpt-6.1-terra",
        "gpt-6-luna",
        "gpt-5.5",
        "gpt-5.4",
    ]
    .iter()
    .any(|prefix| model == *prefix || model.starts_with(&format!("{prefix}-")));
    supported_model.then_some(effort.as_str())
}

fn user_content(m: &aone_chat::context::Message) -> Value {
    let imgs = image_parts(m);
    if imgs.is_empty() {
        return json!(m.content);
    }
    let mut parts = vec![json!({"type": "text", "text": m.content})];
    parts.extend(
        imgs.iter()
            .map(|i| json!({"type": "image_url", "image_url": {"url": i.data_url()}})),
    );
    Value::Array(parts)
}

impl ModelProvider for OpenAiProvider {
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
        let key_lease = match self.keys.lease() {
            Ok(lease) if !lease.is_empty() => Some(lease),
            Ok(_) if !self.key_required => None,
            Err(crate::credential::CredentialAvailability::NotConfigured) if !self.key_required => None,
            Ok(_) => {
                return Err(crate::gemini::missing_key_error(
                    crate::credential::CredentialAvailability::NotConfigured,
                    "provider",
                ));
            }
            Err(availability) => {
                return Err(crate::gemini::missing_key_error(availability, "provider"));
            }
        };
        // The lease stays alive until the entire SSE response has been consumed. This is the
        // only temporary String copy, and its allocation is zeroized at scope exit.
        let authorization = match key_lease.as_ref() {
            Some(lease) => {
                let key = lease.as_str().map_err(|_| ProviderError::new(
                    "credential_invalid_encoding",
                    "stored provider credential is not valid UTF-8",
                    false,
                ))?;
                Some(Zeroizing::new(format!("Bearer {key}")))
            }
            None => None,
        };
        let mut msgs = vec![json!({"role": "system", "content": q.system_prompt})];
        msgs.extend(
            non_empty(&q.messages)
                .filter(|m| m.role != "system")
                .map(|m| match role_for(&m.role, "assistant") {
                    "user" => json!({"role": "user", "content": user_content(m)}),
                    r => json!({"role": r, "content": m.content}),
                }),
        );
        if !history.is_empty() {
            let calls: Vec<Value> = history
                .iter()
                .map(|h| {
                    json!({"id": h.call.id, "type": "function", "function": {
                        "name": h.call.name, "arguments": h.call.arguments.to_string()}})
                })
                .collect();
            msgs.push(json!({"role": "assistant", "content": null, "tool_calls": calls}));
            msgs.extend(
                history.iter().map(
                    |h| json!({"role": "tool", "tool_call_id": h.call.id, "content": h.result}),
                ),
            );
        }
        let mut body = json!({"model": route.model, "messages": msgs, "stream": true});
        if let Some(effort) =
            q.thinking_effort.and_then(|level| {
                openai_effort_level(&self.base_url, &route.model, level)
            })
        {
            body["reasoning_effort"] = json!(effort);
        }
        if !tools.is_empty() {
            body["tools"] = tools
                .iter()
                .map(|t| {
                    json!({"type": "function", "function": {
                    "name": t.name, "description": t.description, "parameters": t.schema}})
                })
                .collect();
        }
        let agent = guarded_agent(
            &self.endpoint(),
            q.timeout.min(std::time::Duration::from_secs(5)),
            q.timeout,
            true,
            true,
            cancel,
        )?;
        let mut request = agent.post(&self.endpoint());
        if let Some(value) = authorization.as_ref() {
            request = request.set("Authorization", value.as_str());
        }
        let resp = request.send_json(body).map_err(map_error)?;
        let mut full = String::new();
        let mut acc = ToolAcc::default();
        let mut finish: Option<String> = None;
        for_each_line(BufReader::new(resp.into_reader()), cancel, |line| {
            let Some(data) = line.strip_prefix("data:") else {
                return Ok(false);
            };
            let data = data.trim();
            if data == "[DONE]" {
                return Ok(true);
            }
            let v: Value = serde_json::from_str(data).map_err(|_| {
                ProviderError::new("bad_response", "provider sent an unreadable stream", true)
            })?;
            if v.get("error").is_some() {
                return Err(ProviderError::new("server_error", "provider failed", true));
            }
            if let Some(reason) = v["choices"][0]["finish_reason"].as_str() {
                finish = Some(reason.to_owned());
            }
            let delta = &v["choices"][0]["delta"];
            if let Some(t) = delta["content"].as_str().filter(|t| !t.is_empty()) {
                full.push_str(t);
                emit(t);
            }
            for c in delta["tool_calls"].as_array().into_iter().flatten() {
                acc.push(
                    c["index"].as_u64().unwrap_or(0) as usize,
                    c["id"].as_str(),
                    c["function"]["name"].as_str(),
                    c["function"]["arguments"].as_str().unwrap_or(""),
                );
            }
            Ok(false)
        })?;
        let calls = if cancel.load(std::sync::atomic::Ordering::SeqCst) {
            Vec::new()
        } else {
            // A dropped connection or a cut-off answer must not pass as complete.
            match finish.as_deref() {
                None => return Err(ProviderError::new("stream_incomplete", "provider stream ended early", true)),
                Some("length") => return Err(ProviderError::new("response_truncated", "the reply hit the output limit", false)),
                Some("content_filter") => return Err(ProviderError::new("blocked", "the provider filtered the reply", false)),
                Some(_) => {}
            }
            acc.finish()?
        };
        Ok(TurnOutput { text: full, calls })
    }
}


#[cfg(test)]
mod thinking_effort_tests {
    use super::openai_effort_level;
    use aone_chat::route::ThinkingEffort;

    #[test]
    fn reasoning_effort_is_scoped_to_the_official_host_and_known_models() {
        let host = "https://api.openai.com/v1";
        assert_eq!(
            openai_effort_level(host, "gpt-6.3-astra", ThinkingEffort::High),
            Some("high")
        );
        assert_eq!(
            openai_effort_level(host, "gpt-5.5", ThinkingEffort::XHigh),
            Some("xhigh")
        );
        assert_eq!(
            openai_effort_level(host, "gpt-6-luna", ThinkingEffort::Minimal),
            Some("minimal")
        );
        assert_eq!(
            openai_effort_level(host, "gpt-4.1", ThinkingEffort::High),
            None
        );
        assert_eq!(
            openai_effort_level("https://openrouter.ai/api/v1", "gpt-6.3-astra", ThinkingEffort::High),
            None
        );
        assert_eq!(
            openai_effort_level("http://127.0.0.1:11434/v1", "gpt-6.3-astra", ThinkingEffort::High),
            None
        );
        assert_eq!(
            openai_effort_level("not a URL", "gpt-6.3-astra", ThinkingEffort::High),
            None
        );
    }
}
