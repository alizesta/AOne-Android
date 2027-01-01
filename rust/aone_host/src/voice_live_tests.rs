//! Tests of `voice_live` (module `voice_live::tests`).

use super::*;
use aone_app::voice::GeminiLiveConfig;
use std::sync::Mutex;
use std::time::Duration;

struct Recorder(Mutex<Vec<String>>);

impl LiveToolSink for Recorder {
    fn send(&self, function_responses: &str) -> bool {
        self.0.lock().unwrap().push(function_responses.to_owned());
        true
    }
}

struct Echo {
    cancelled: Mutex<Vec<String>>,
}

impl LiveToolExecutor for Echo {
    fn call(&self, id: &str, name: &str, args: &Value) -> Value {
        match name {
            "boom" => panic!("executor panic"),
            "plain" => json!("not an object"),
            _ => json!({"output": format!("{id}:{}", args["x"])}),
        }
    }
    fn cancel(&self, ids: &[String]) {
        self.cancelled.lock().unwrap().extend_from_slice(ids);
    }
}

fn call_event(calls: Value) -> String {
    json!({"type": "tool_call", "details": {"functionCalls": calls}}).to_string()
}

#[test]
fn startup_diagnostics_redact_credentials_bound_length_and_keep_model_identity() {
    let key = SecretLease::new(b"private-google-key".to_vec()).expect("test key");
    let detail = safe_live_startup_detail(
        "Gemini rejected setup with private-google-key and HTTP 401",
        &key,
    );
    assert!(!detail.contains("private-google-key"));
    assert!(detail.contains("[REDACTED]"));
    assert!(detail.contains("HTTP 401"));

    let long = "x".repeat(700);
    assert_eq!(safe_live_startup_detail(&long, &key).len(), 512);
    assert_eq!(
        live_model_label(r#"{"setup":{"model":"models/gemini-live-1"}}"#),
        "gemini-live-1"
    );
}

#[test]
fn fallback_setup_payload_replaces_only_the_live_model() {
    let payload = r#"{"setup":{"model":"models/gemini-live-1","responseModalities":["AUDIO"]}}"#;
    let fallback = setup_payload_for_model(payload, "gemini-3.1-flash-live-preview")
        .expect("valid setup payload");
    let value: Value = serde_json::from_str(&fallback).expect("valid JSON");
    assert_eq!(value["setup"]["model"], "models/gemini-3.1-flash-live-preview");
    assert_eq!(value["setup"]["responseModalities"][0], "AUDIO");
}


fn models(payloads: &[String]) -> Vec<String> {
    payloads
        .iter()
        .map(|p| {
            let value: Value = serde_json::from_str(p).expect("setup JSON");
            value["setup"]["model"].as_str().expect("model").to_owned()
        })
        .collect()
}

#[test]
fn default_live_route_tries_live_1_then_4_then_38() {
    let payload = r#"{"setup":{"responseModalities":["AUDIO"]}}"#;
    let payloads = setup_payloads_for_live_models(payload, None).expect("valid model route");
    assert_eq!(
        models(&payloads),
        ["models/gemini-live-1", "models/gemini-4-live", "models/gemini-3.8-live"]
    );
}

#[test]
fn explicit_live_model_selection_is_not_rewritten() {
    for selected in ["gemini-live-1", "gemini-4-live", "gemini-3.8-live"] {
        let payload = format!(r#"{{"setup":{{"model":"models/{selected}"}}}}"#);
        let payloads = setup_payloads_for_live_models(&payload, None)
            .expect("explicit model selection should be retained");
        assert_eq!(models(&payloads)[0], format!("models/{selected}"));
        if selected != "gemini-live-1" {
            assert_eq!(payloads.len(), 1, "explicit non-default model must not gain implicit fallbacks");
        }
    }
}

#[test]
fn configured_live_fallback_is_respected_without_changing_primary() {
    let payload = r#"{"setup":{"model":"models/gemini-live-1"}}"#;
    let payloads = setup_payloads_for_live_models(payload, Some("gemini-live-custom"))
        .expect("valid model chain");
    let primary: Value = serde_json::from_str(&payloads[0]).expect("primary JSON");
    let fallback: Value = serde_json::from_str(payloads.last().unwrap()).expect("fallback JSON");
    assert_eq!(primary["setup"]["model"], "models/gemini-live-1");
    assert_eq!(models(&payloads), [
        "models/gemini-live-1",
        "models/gemini-4-live",
        "models/gemini-3.8-live",
        "models/gemini-live-custom"
    ]);
    assert_eq!(fallback["setup"]["model"], "models/gemini-live-custom");
}

#[test]
fn explicit_non_gemini_live_1_primary_is_preserved_without_implicit_fallback() {
    let payload = r#"{"setup":{"model":"models/gemini-live-duplex-1"}}"#;
    let payloads = setup_payloads_for_live_models(payload, None)
        .expect("valid model chain");
    assert_eq!(payloads.len(), 1);
    let primary: Value = serde_json::from_str(&payloads[0]).expect("primary JSON");
    assert_eq!(primary["setup"]["model"], "models/gemini-live-duplex-1");
}

fn wait_for(sink: &Recorder, count: usize) -> Vec<Value> {
    for _ in 0..300 {
        if sink.0.lock().unwrap().len() >= count {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    sink.0.lock().unwrap().iter().map(|m| serde_json::from_str(m).unwrap()).collect()
}

#[test]
fn live_tool_calls_run_through_the_executor_and_answer_the_model() {
    let sink = Arc::new(Recorder(Mutex::new(Vec::new())));
    let executor = Arc::new(Echo { cancelled: Mutex::new(Vec::new()) });
    let relay = LiveToolRelay::new(executor.clone(), sink.clone());
    relay.handle_event(&call_event(json!([{"id": "c1", "name": "desktop_screen", "args": {"x": 5}}])));
    relay.handle_event(&call_event(json!([{"id": "c2", "name": "boom", "args": {}}])));
    relay.handle_event(&call_event(json!([{"id": "c3", "name": "plain", "args": {}}])));
    // Malformed calls and unrelated events are ignored.
    relay.handle_event(&call_event(json!([{"name": "no_id"}])));
    relay.handle_event(r#"{"type":"usage","details":{}}"#);
    relay.handle_event("not json");
    relay.handle_event(&json!({"type": "tool_call_cancellation", "details": {"ids": ["c9"]}}).to_string());

    let responses = wait_for(&sink, 3);
    assert_eq!(responses.len(), 3, "{responses:?}");
    let by_id = |id: &str| {
        responses.iter().find(|r| r[0]["id"] == id)
            .unwrap_or_else(|| panic!("{id}: {responses:?}"))[0].clone()
    };
    assert_eq!(by_id("c1")["name"], "desktop_screen");
    assert_eq!(by_id("c1")["response"]["output"], "c1:5");
    assert!(by_id("c2")["response"]["error"].as_str().unwrap().contains("unexpectedly"));
    assert_eq!(by_id("c3")["response"]["output"], "not an object");
    assert_eq!(*executor.cancelled.lock().unwrap(), vec!["c9".to_owned()]);
    for _ in 0..300 {
        if relay.in_flight() == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(relay.in_flight(), 0);
}

struct Blocking(Mutex<bool>, std::sync::Condvar);

impl LiveToolExecutor for Blocking {
    fn call(&self, _: &str, _: &str, _: &Value) -> Value {
        let mut released = self.0.lock().unwrap();
        while !*released {
            released = self.1.wait(released).unwrap();
        }
        json!({"output": "done"})
    }
    fn cancel(&self, _: &[String]) {}
}

#[test]
fn a_fifth_concurrent_live_tool_call_is_refused_not_queued() {
    let sink = Arc::new(Recorder(Mutex::new(Vec::new())));
    let executor = Arc::new(Blocking(Mutex::new(false), std::sync::Condvar::new()));
    let relay = LiveToolRelay::new(executor.clone(), sink.clone());
    for n in 0..5 {
        relay.handle_event(&call_event(json!([{"id": format!("c{n}"), "name": "slow", "args": {}}])));
    }
    let busy = wait_for(&sink, 1);
    assert_eq!(busy.len(), 1);
    assert_eq!(busy[0][0]["id"], "c4");
    assert!(busy[0][0]["response"]["error"].as_str().unwrap().contains("too many"));
    *executor.0.lock().unwrap() = true;
    executor.1.notify_all();
    assert_eq!(wait_for(&sink, 5).len(), 5);
}

#[test]
fn search_falls_back_to_the_same_session_without_it() {
    let with = r#"{"setup":{"tools":[{"googleSearch":{}},{"functionDeclarations":[]}]}}"#.to_owned();
    let out = with_search_fallback(vec![with.clone()]);
    assert_eq!(out, vec![with, r#"{"setup":{"tools":[{"functionDeclarations":[]}]}}"#.to_owned()]);
    assert_eq!(with_search_fallback(vec!["{}".to_owned()]).len(), 1);
}

#[test]
fn tools_and_guidance_are_merged_into_the_live_setup_only_when_there_are_tools() {
    let base = r#"{"setup":{"model":"models/m","systemInstruction":{"parts":[{"text":"hi"}]}}}"#;
    assert_eq!(setup_with_tools(base, vec![], Some("g".into())).unwrap(), base);
    let merged: Value = serde_json::from_str(
        &setup_with_tools(base, vec![json!({"name": "desktop_screen"})], Some("see".into())).unwrap(),
    ).unwrap();
    assert_eq!(merged["setup"]["tools"][0]["functionDeclarations"][0]["name"], "desktop_screen");
    assert_eq!(merged["setup"]["systemInstruction"]["parts"][1]["text"], "see");
    assert_eq!(merged["setup"]["systemInstruction"]["parts"][0]["text"], "hi");
    let bare = setup_with_tools(r#"{"setup":{}}"#, vec![json!({"name": "a"})], Some("x".into())).unwrap();
    let bare: Value = serde_json::from_str(&bare).unwrap();
    assert_eq!(bare["setup"]["systemInstruction"]["parts"][0]["text"], "x");
    assert!(setup_with_tools("nope", vec![json!({})], None).is_err());
    assert!(setup_with_tools(r#"{"x":1}"#, vec![json!({})], None).is_err());
}

#[test]
fn long_sessions_get_context_compression_unless_one_is_already_set() {
    let added: Value = serde_json::from_str(
        &setup_with_compression(r#"{"setup":{"model":"models/m"}}"#).unwrap(),
    )
    .unwrap();
    let compression = &added["setup"]["contextWindowCompression"];
    assert_eq!(compression["triggerTokens"], 16_000);
    assert_eq!(compression["slidingWindow"]["targetTokens"], 8_000);
    assert_eq!(added["setup"]["model"], "models/m");
    let kept: Value = serde_json::from_str(
        &setup_with_compression(r#"{"setup":{"contextWindowCompression":{"triggerTokens":9}}}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(kept["setup"]["contextWindowCompression"]["triggerTokens"], 9);
    assert!(setup_with_compression("nope").is_err());
    assert!(setup_with_compression(r#"{"x":1}"#).is_err());
}

#[test]
fn deferred_tools_do_nothing_until_installed() {
    let deferred = DeferredLiveTools::default();
    assert!(deferred.declarations().is_empty() && deferred.guidance().is_none());
    assert!(deferred.call("1", "x", &json!({}))["error"].as_str().is_some());
    let executor = Arc::new(Echo { cancelled: Mutex::new(Vec::new()) });
    assert!(deferred.install(executor.clone()));
    assert!(!deferred.install(executor));
    assert_eq!(deferred.call("1", "t", &json!({"x": 2}))["output"], "1:2");
}

#[test]
fn startup_cancellation_is_forwarded_to_the_live_bridge() {
    let result = HostGeminiLiveTransportFactory.start(
        GeminiLiveConfig {
            api_key: aone_app::credentials::SecretLease::new(b"test-key".to_vec())
                .expect("test credential lease"),
            setup_payload: r#"{"setup":{}}"#.into(),
            input_device: "unused-input".into(),
            output_device: "unused-output".into(),
            mic_gain: 1.0,
            output_gain: 1.0,
            fallback_api_keys: Vec::new(),
            fallback_model: None,
        },
        Arc::new(AtomicBool::new(true)),
    );
    // a start cancelled before any attempt is reported as not ready, not as a failure
    assert!(matches!(result, Err(VoiceError::NotReady)));
}

#[test]
fn bridge_initialization_failure_is_mapped_to_the_safe_voice_error() {
    let result = HostGeminiLiveTransportFactory.start(
        GeminiLiveConfig {
            api_key: aone_app::credentials::SecretLease::new(b"test-key".to_vec())
                .expect("test credential lease"),
            setup_payload: String::new(),
            input_device: String::new(),
            output_device: String::new(),
            mic_gain: 1.0,
            output_gain: 1.0,
            fallback_api_keys: Vec::new(),
            fallback_model: None,
        },
        Arc::new(AtomicBool::new(false)),
    );
    assert!(matches!(result, Err(VoiceError::LiveInitializationFailed)));
}
