//! Tests of the voice runtime service and its Live/local seams (module `voice::tests`).

use super::*;
use crate::{Phase, RuntimeBuilder};

struct FakeLiveTransport {
    dropped: Arc<std::sync::atomic::AtomicBool>,
    frames_sent: Arc<std::sync::atomic::AtomicUsize>,
}

impl Drop for FakeLiveTransport {
    fn drop(&mut self) {
        self.dropped
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

impl LiveVoiceTransport for FakeLiveTransport {
    fn send_video_frame(&self, jpeg: &[u8]) -> bool {
        if jpeg == b"jpeg" {
            self.frames_sent
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    fn clear_video_frame(&self) {}

    fn video_stats(&self) -> Option<super::LiveVideoStats> {
        Some(super::LiveVideoStats {
            transport: 7,
            written: self.frames_sent.load(std::sync::atomic::Ordering::SeqCst) as u64,
            ..Default::default()
        })
    }

    fn drain_events(&self) -> Vec<String> {
        vec!["connected".to_owned()]
    }

    fn interrupt(&self) -> Result<u64, VoiceError> {
        Ok(77)
    }

    fn output_level(&self) -> f32 {
        0.25
    }

    fn is_stopped(&self) -> bool {
        false
    }
}

struct FakeLiveTransportFactory {
    starts: Arc<std::sync::atomic::AtomicUsize>,
    dropped: Arc<std::sync::atomic::AtomicBool>,
    frames_sent: Arc<std::sync::atomic::AtomicUsize>,
}

impl LiveVoiceTransportFactory for FakeLiveTransportFactory {
    fn start(
        &self,
        config: GeminiLiveConfig,
        _cancel: Arc<AtomicBool>,
    ) -> Result<Box<dyn LiveVoiceTransport>, VoiceError> {
        assert_eq!(config.api_key.as_str(), Ok("test-key"));
        self.starts
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Box::new(FakeLiveTransport {
            dropped: Arc::clone(&self.dropped),
            frames_sent: Arc::clone(&self.frames_sent),
        }))
    }
}

struct FailingLiveTransportFactory;

impl LiveVoiceTransportFactory for FailingLiveTransportFactory {
    fn start(
        &self,
        _config: GeminiLiveConfig,
        _cancel: Arc<AtomicBool>,
    ) -> Result<Box<dyn LiveVoiceTransport>, VoiceError> {
        Err(VoiceError::LiveInitializationFailedWithDetail(
            "gemini-live-1 · Google key slot 1: HTTP 503 UNAVAILABLE".to_owned(),
        ))
    }
}

fn valid_live_config() -> GeminiLiveConfig {
    GeminiLiveConfig {
        api_key: SecretLease::new(b"test-key".to_vec()).expect("test secret lease"),
        fallback_api_keys: Vec::new(),
        fallback_model: None,
        setup_payload: r#"{"setup":{}}"#.into(),
        input_device: "test-input".into(),
        output_device: "test-output".into(),
        mic_gain: 1.0,
        output_gain: 1.0,
    }
}

#[test]
fn live_voice_transport_is_injected_and_dropped_with_the_runtime_session() {
    let starts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let dropped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let frames_sent = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let factory = Arc::new(FakeLiveTransportFactory {
        starts: Arc::clone(&starts),
        dropped: Arc::clone(&dropped),
        frames_sent: Arc::clone(&frames_sent),
    });
    let service = VoiceRuntimeService::new().with_live_transport_factory(factory);
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();

    // No transport, microphone capture or frame forwarding exists before explicit consent.
    assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(frames_sent.load(std::sync::atomic::Ordering::SeqCst), 0);
    handle.open_gemini_live(valid_live_config()).unwrap();
    assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(handle.send_live_video_frame(b"jpeg"), Ok(true));
    assert_eq!(frames_sent.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(handle.live_video_stats().unwrap().unwrap().written, 1);
    handle.clear_live_video_frame().unwrap();
    assert_eq!(handle.drain_live_events().unwrap(), vec!["connected"]);
    assert_eq!(handle.interrupt().unwrap(), 77);
    assert_eq!(handle.live_output_level().unwrap(), 0.25);
    assert_eq!(handle.is_live_stopped().unwrap(), false);

    runtime.shutdown();
    assert!(dropped.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn video_counters_of_a_run_start_at_zero_even_on_a_replaced_transport() {
    let start = super::LiveVideoStats {
        transport: 1,
        written: 4,
        replaced: 1,
        failed: 1,
        last_written_unix_ms: Some(10),
    };
    let later = super::LiveVideoStats {
        written: 6,
        failed: 2,
        last_written_unix_ms: Some(20),
        ..start
    };
    let run = later.since(start);
    assert_eq!((run.written, run.replaced, run.failed), (2, 0, 1));
    assert_eq!(run.last_written_unix_ms, Some(20));

    // Nothing written in this run yet: the older write is not this run's.
    assert_eq!(start.since(start).last_written_unix_ms, None);

    let replaced = super::LiveVideoStats {
        transport: 2,
        written: 1,
        ..Default::default()
    };
    assert_eq!(replaced.since(start).written, 1);
}

#[test]
fn gemini_live_fails_closed_when_host_does_not_inject_a_transport_factory() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();

    assert_eq!(
        handle.open_gemini_live(valid_live_config()),
        Err(VoiceError::LiveInitializationFailed)
    );
    assert_eq!(
        handle.status().unwrap().last_error_code,
        Some("voice.live_initialization_failed")
    );
    runtime.shutdown();
}

#[test]
fn voice_status_preserves_the_safe_gemini_live_startup_diagnostic() {
    let service = VoiceRuntimeService::new()
        .with_live_transport_factory(Arc::new(FailingLiveTransportFactory));
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();

    let error = handle
        .open_gemini_live(valid_live_config())
        .expect_err("the fake transport intentionally fails");
    assert_eq!(error.code(), "voice.live_initialization_failed");
    let status = handle.status().unwrap();
    assert_eq!(
        status.last_error_code,
        Some("voice.live_initialization_failed")
    );
    assert_eq!(
        status.last_error_detail.as_deref(),
        Some("gemini-live-1 · Google key slot 1: HTTP 503 UNAVAILABLE")
    );

    runtime.shutdown();
}

#[test]
fn voice_event_queue_is_bounded_and_drained_in_fifo_order() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    for id in 0..260 {
        enqueue_voice_event(&service.events, json!({"id": id}));
    }

    let first = handle.drain_events(0).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0]["id"], 4);
    let next = handle.drain_events(500).unwrap();
    assert_eq!(next.len(), 128);
    assert_eq!(next[0]["id"], 5);
    assert_eq!(next[127]["id"], 132);
    let last = handle.drain_events(128).unwrap();
    assert_eq!(last.len(), 127);
    assert_eq!(last[0]["id"], 133);
    assert_eq!(last[126]["id"], 259);
}

#[test]
fn voice_event_poller_starts_and_stops_with_runtime_lifecycle() {
    let mut service = VoiceRuntimeService::new();
    crate::Service::recover(&mut service).unwrap();
    crate::Service::start(&mut service).unwrap();
    assert!(service.poller.is_some());
    crate::Service::stop(&mut service);
    assert!(service.poller.is_none());
    assert!(service.poller_done.is_none());
}

#[test]
fn close_active_cancels_an_in_flight_voice_open_and_restores_ready_state() {
    let mut service = VoiceRuntimeService::new();
    crate::Service::recover(&mut service).unwrap();
    crate::Service::start(&mut service).unwrap();
    let handle = service.handle();
    let cancel = handle.begin_open().unwrap();

    assert_eq!(handle.close_active(), Ok(()));
    assert!(cancel.load(Ordering::Acquire));
    let cancelling = handle.status().unwrap();
    assert_eq!(cancelling.phase, VoicePhase::Ready);
    assert!(cancelling.opening);
    // a second stop while the worker unwinds must not fail
    assert_eq!(handle.close_active(), Ok(()));

    assert_eq!(
        handle.finish_open(Err(VoiceError::OpenPanicked)),
        Err(VoiceError::NotReady)
    );
    let cancelled = handle.status().unwrap();
    assert_eq!(cancelled.phase, VoicePhase::Ready);
    assert!(!cancelled.opening);
    assert_eq!(cancelled.last_error_code, Some("voice.not_ready"));
    crate::Service::stop(&mut service);
}

#[test]
fn runtime_shutdown_is_bounded_while_a_voice_route_is_opening() {
    let mut service = VoiceRuntimeService::new();
    crate::Service::recover(&mut service).unwrap();
    crate::Service::start(&mut service).unwrap();
    let handle = service.handle();
    {
        let mut state = handle.lock().unwrap();
        state.opening = true;
    }

    let started = std::time::Instant::now();
    crate::Service::stop(&mut service);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    let stopped = handle.status().unwrap();
    assert_eq!(stopped.phase, VoicePhase::Stopped);
    assert!(stopped.opening);

    assert_eq!(
        handle.finish_open(Err(VoiceError::OpenPanicked)),
        Err(VoiceError::OpenPanicked)
    );
    let settled = handle.status().unwrap();
    assert_eq!(settled.phase, VoicePhase::Stopped);
    assert!(!settled.opening);
}

#[test]
fn kitten_profile_falls_back_to_cloud_for_persian() {
    let profile = ResolvedVoiceProfile::from_settings(
        "kira",
        &serde_json::json!({"engine":"kitten","voice_id":"expr-voice-2-female"}),
        &serde_json::json!("piper"),
        &serde_json::json!("piper"),
        &serde_json::json!(0),
        &serde_json::json!(0.9),
        &serde_json::json!("A:/voices/default.onnx"),
        &Value::Null,
    )
    .expect("Kitten profile");
    assert_eq!(profile.engine, "kitten");
    assert_eq!(profile.model_id.as_deref(), Some("expr-voice-2-female"));
    assert_eq!(
        profile.fallback_model_id.as_deref(),
        None
    );
    assert!(contains_arabic_script("سلام دنیا"));
    assert!(!contains_arabic_script("Hello there"));
}

#[test]
fn cloud_tts_aliases_resolve_to_the_shared_cloud_wav_engine() {
    for alias in ["cloud", "gemini", "gemini_cloud", "gemini_tts", "cloud_wav"] {
        let profile = ResolvedVoiceProfile::from_settings(
            "kira",
            &Value::Null,
            &serde_json::json!(alias),
            &Value::Null,
            &serde_json::json!(0),
            &serde_json::json!(0.9),
            &Value::Null,
            &serde_json::json!("gemini-2.5-flash-preview-tts"),
        )
        .expect("cloud profile");
        assert_eq!(profile.engine, "cloud_wav");
    }
}

#[test]
fn voice_profile_uses_scoped_backend_and_clamps_global_audio_controls() {
    let profile = ResolvedVoiceProfile::from_settings(
        "kira",
        &serde_json::json!({"backend":"kitten","voice_id":"aone-voice"}),
        &serde_json::json!("piper"),
        &serde_json::json!("piper"),
        &serde_json::json!(500),
        &serde_json::json!(3.0),
        &serde_json::json!(""),
        &Value::Null,
    )
    .unwrap();

    assert_eq!(profile.engine, "kitten");
    assert_eq!(profile.rate_milli, 1500);
    assert_eq!(profile.volume_milli, 2000);
}

#[test]
fn voice_profile_rejects_invalid_character_identity() {
    let result = ResolvedVoiceProfile::from_settings(
        "../kira",
        &serde_json::json!({}),
        &serde_json::json!("piper"),
        &serde_json::json!("piper"),
        &serde_json::json!(0),
        &serde_json::json!(0.9),
        &serde_json::json!(""),
        &Value::Null,
    );
    assert_eq!(result, Err(VoiceError::InvalidConfiguration));
}

struct PiperExitEvidenceCollector {
    records: std::sync::Mutex<Vec<crate::crash_evidence::CrashEvidence>>,
}

impl crate::crash_evidence::CrashEvidenceSink for PiperExitEvidenceCollector {
    fn record(&self, evidence: &crate::crash_evidence::CrashEvidence) -> Result<(), ()> {
        self.records.lock().map_err(|_| ())?.push(evidence.clone());
        Ok(())
    }
}

#[test]
fn voice_piper_exit_observer_records_before_crash_evidence_runtime_stops() {
    let sink = Arc::new(PiperExitEvidenceCollector {
        records: std::sync::Mutex::new(Vec::new()),
    });
    let crash_service =
        crate::crash_evidence::CrashEvidenceRuntimeService::new_without_panic_hook(
            4,
            sink.clone(),
        );
    let crash_handle = crash_service.handle();
    let voice_service = VoiceRuntimeService::new().with_crash_evidence(crash_handle);
    let voice_handle = voice_service.handle();
    let mut runtime = RuntimeBuilder::new()
        .register(voice_service)
        .register(crash_service)
        .build()
        .expect("Runtime dependency ordering");
    assert_eq!(
        runtime.start_order().as_slice(),
        &["crash_evidence", "voice"][..]
    );
    runtime.start().expect("Runtime start");

    let observer = voice_handle.tts_process_exit_observer();
    observer(Some(23));
    let asr_observer = voice_handle.asr_exit_observer();
    asr_observer(AsrExitKind::NativeWorker, "sherpa_asr_worker", None);
    asr_observer(AsrExitKind::ChildProcess, "sherpa_asr_host", Some(17));
    runtime.shutdown();

    let records = sink.records.lock().expect("Crash Evidence records");
    // Normal poller shutdown is not crash evidence anymore (BUG-066).
    assert_eq!(records.len(), 3);
    assert_eq!(
        records
            .iter()
            .filter(|record| record.kind
                == crate::crash_evidence::CrashEvidenceKind::ChildProcessExit)
            .count(),
        2
    );
    assert_eq!(
        records
            .iter()
            .filter(|record| record.kind
                == crate::crash_evidence::CrashEvidenceKind::NativeWorkerExit)
            .count(),
        1
    );
    assert!(records.iter().any(|record| record.process_name.as_deref()
        == Some("sherpa_asr_host")
        && record.exit_code == Some(17)));
    assert!(records
        .iter()
        .any(|record| record.worker_name.as_deref() == Some("sherpa_asr_worker")));
    assert!(!records
        .iter()
        .any(|record| record.worker_name.as_deref() == Some("voice_event_poller")));
    assert_eq!(
        records[0].process_name.as_deref(),
        Some("tts_host")
    );
    assert_eq!(records[0].exit_code, Some(23));
    assert_eq!(
        records[0].payload_kind,
        crate::crash_evidence::PanicPayloadKind::None
    );
}

#[test]
fn voice_service_is_registered_and_started_without_claiming_audio_devices() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();

    assert_eq!(handle.status().unwrap().phase, VoicePhase::Built);
    runtime.start().unwrap();

    let status = handle.status().unwrap();
    assert_eq!(status.phase, VoicePhase::Ready);
    assert!(!status.opening);
    assert_eq!(status.active_route, None);
    assert_eq!(runtime.phase(), Phase::Ready);

    runtime.shutdown();
    assert_eq!(handle.status().unwrap().phase, VoicePhase::Stopped);
}

#[test]
fn local_voice_cannot_open_before_the_application_runtime_is_ready() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let config = LocalVoiceConfig {
        asr_host_path: "host.exe".into(),
        asr_model_path: "model.onnx".into(),
        asr_tokens_path: "tokens.txt".into(),

        input_device: String::new(),
        output_device: String::new(),
        sensitivity: 100,
        barge_in_enabled: true,
        mic_gain: 1.0,
        asr_threads: 4,
        asr_timeout_seconds: 30,

        initial_turn_epoch: 1,
    };

    assert_eq!(handle.open_local(config), Err(VoiceError::NotReady));
    assert_eq!(handle.status().unwrap().phase, VoicePhase::Built);
    assert!(!handle.status().unwrap().opening);
}

#[test]
fn local_operations_fail_closed_when_no_session_is_open() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();

    assert_eq!(handle.poll_local(), Err(VoiceError::NotOpen));
    assert_eq!(handle.interrupt(), Err(VoiceError::NotOpen));
    assert_eq!(handle.set_muted(true), Err(VoiceError::NotOpen));
    assert!(matches!(handle.local_metrics(), Err(VoiceError::NotOpen)));

    runtime.shutdown();
}

#[test]
fn closing_an_absent_session_is_idempotent_while_service_is_ready() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();

    assert!(handle.close_active().is_ok());
    assert!(handle.close_active().is_ok());
    assert!(handle.close_local().is_ok());
    assert_eq!(handle.status().unwrap().active_route, None);

    runtime.shutdown();
}

#[test]
fn stopped_service_rejects_late_voice_operations() {
    let service = VoiceRuntimeService::new();
    let handle = service.handle();
    let mut runtime = RuntimeBuilder::new().register(service).build().unwrap();
    runtime.start().unwrap();
    runtime.shutdown();

    assert_eq!(handle.poll_local(), Err(VoiceError::NotReady));
    assert_eq!(handle.status().unwrap().phase, VoicePhase::Stopped);
}

#[test]
fn route_selection_uses_local_fallback_only_when_explicitly_enabled() {
    let fallback = plan_voice_route(VoiceRoute::GeminiLive, true, false, true).unwrap();
    assert_eq!(fallback.active, VoiceRoute::Local);
    assert_eq!(fallback.fallback_reason, Some("gemini_live_unavailable"));

    assert!(plan_voice_route(VoiceRoute::GeminiLive, true, false, false).is_err());
}

#[test]
fn an_available_live_route_is_not_silently_replaced_by_local() {
    let decision = plan_voice_route(VoiceRoute::GeminiLive, true, true, true).unwrap();
    assert_eq!(decision.active, VoiceRoute::GeminiLive);
    assert_eq!(decision.fallback_reason, None);
}
