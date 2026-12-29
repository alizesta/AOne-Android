//! Tests of the Live transport; included from `transport.rs` as `mod tests`.

use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcm_assembler_reframes_arbitrary_chunks_into_exact_40ms_packets() {
        let mut assembler = PcmPacketAssembler::new();
        assert!(assembler.push(&vec![1u8; 700]).expect("aligned chunk").is_empty());
        let packets = assembler.push(&vec![2u8; 1_220]).expect("aligned chunk");
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0].len(), OUTPUT_PACKET_BYTES);
        assert_eq!(&packets[0][..700], &vec![1; 700]);
        assert_eq!(&packets[0][700..], &vec![2; 1_220]);
        assert!(assembler.flush_padded().is_none());
    }

    #[test]
    fn pcm_assembler_pads_only_the_final_partial_packet_and_can_clear_on_interrupt() {
        let mut assembler = PcmPacketAssembler::new();
        assembler.push(&[1, 2, 3, 4]).expect("aligned PCM");
        let final_packet = assembler.flush_padded().expect("partial packet should flush");
        assert_eq!(final_packet.len(), OUTPUT_PACKET_BYTES);
        assert_eq!(&final_packet[..4], &[1, 2, 3, 4]);
        assert!(final_packet[4..].iter().all(|sample| *sample == 0));

        assembler.push(&[5, 6]).expect("aligned PCM");
        assembler.clear();
        assert!(assembler.flush_padded().is_none());
        assert!(assembler.push(&[1]).is_err());
    }

    #[test]
    fn secret_string_debug_never_discloses_credential_material() {
        let secret = SecretString::new("canary-gemini-live-key".to_owned());
        assert_eq!(format!("{secret:?}"), "SecretString([REDACTED])");
        assert!(!format!("{secret:?}").contains("canary-gemini-live-key"));
    }

    #[test]
    fn websocket_url_encodes_api_key_as_a_query_value() {
        let endpoint = build_live_url("a+b/c?d&x");
        let url = url::Url::parse(endpoint.as_str()).expect("URL should parse");
        let value = url.query_pairs()
            .find(|(key, _)| key == "key")
            .map(|(_, value)| value.into_owned());
        assert_eq!(value.as_deref(), Some("a+b/c?d&x"));
    }

    #[test]
    fn setup_always_enables_resumption_and_uses_only_the_latest_handle() {
        let base = json!({"setup": {"model": "models/test", "sessionResumption": {"transparent": false, "handle": "stale"}}});
        let resumed = setup_with_resumption(&base, Some("fresh")).expect("setup should be valid");
        assert_eq!(resumed["setup"]["sessionResumption"]["handle"], "fresh");
        assert_eq!(resumed["setup"]["sessionResumption"]["transparent"], false);
        assert_eq!(resumed["setup"]["contextWindowCompression"]["slidingWindow"], json!({}));

        let fresh = setup_with_resumption(&base, None).expect("setup should be valid");
        assert!(fresh["setup"]["sessionResumption"].get("handle").is_none());
        let configured = json!({"setup": {"contextWindowCompression": {"triggerTokens": 8000}}});
        let preserved = setup_with_resumption(&configured, None).expect("setup should be valid");
        assert_eq!(preserved["setup"]["contextWindowCompression"]["triggerTokens"], 8000);
    }

    #[test]
    fn go_away_duration_is_parsed_and_bounded_by_supervisor() {
        assert_eq!(parse_duration_ms("60s"), 60_000);
        assert_eq!(parse_duration_ms("0.5s"), 500);
        assert_eq!(parse_duration_ms("invalid"), 250);
    }

    #[test]
    fn api_error_text_redacts_raw_and_url_encoded_credentials() {
        let key = "a+b/c?d&x";
        let raw = json!({"code": 400, "status": "INVALID_ARGUMENT", "message": format!("bad key {key}")});
        let rendered = safe_api_error(&raw, key);
        assert!(!rendered.contains(key));
        assert!(rendered.contains("[REDACTED]"));

        let encoded = url::form_urlencoded::byte_serialize(key.as_bytes()).collect::<String>();
        let encoded_error = json!({"code": 400, "status": "INVALID_ARGUMENT", "message": format!("bad key {encoded}")});
        let rendered = safe_api_error(&encoded_error, key);
        assert!(!rendered.contains(&encoded));
        assert!(rendered.contains("[REDACTED]"));
    }

    #[test]
    fn interrupted_turn_discards_only_the_partial_assistant_transcript() {
        let mut transcripts = TurnTranscripts::default();
        transcripts.push_input("سلام کاربر", Some("fa-IR"));
        transcripts.push_output("جواب نیمه", Some("fa-IR"));
        transcripts.push_output(" اول", None);

        // Barge-in: the partial assistant answer is dropped, the user's input survives.
        transcripts.clear_output();
        assert!(transcripts.take_output().is_none());

        transcripts.push_output("پاسخ کامل جدید", Some("en-US"));
        transcripts.push_input(" ادامه", None);
        assert_eq!(
            transcripts.take_output(),
            Some(("پاسخ کامل جدید".to_owned(), "en-US".to_owned())),
        );
        assert_eq!(
            transcripts.take_input(),
            Some(("سلام کاربر ادامه".to_owned(), "fa-IR".to_owned())),
        );

        // A second interruption with no new output cannot leak language or text either.
        transcripts.push_output("old", Some("de-DE"));
        transcripts.clear_output();
        transcripts.push_output("fresh", None);
        assert_eq!(
            transcripts.take_output(),
            Some(("fresh".to_owned(), String::new())),
        );
    }

    #[test]
    fn transcript_payload_accepts_nested_and_top_level_api_shapes() {
        let nested = json!({
            "serverContent": {
                "inputTranscription": {"text": "hello"},
                "outputTranscription": {"text": "world"}
            }
        });
        let content = nested.get("serverContent");
        assert_eq!(
            transcription_payload(content, &nested, "inputTranscription")
                .and_then(|value| value.get("text")).and_then(Value::as_str),
            Some("hello"),
        );

        let top_level = json!({
            "inputTranscription": {"text": "in"},
            "outputTranscription": {"text": "out"}
        });
        assert_eq!(
            transcription_payload(None, &top_level, "outputTranscription")
                .and_then(|value| value.get("text")).and_then(Value::as_str),
            Some("out"),
        );
    }

    #[test]
    fn authentication_and_bad_setup_errors_are_not_retried() {
        assert!(is_fatal_api_error(&json!({"code": 401, "status": "UNAUTHENTICATED"})));
        assert!(is_fatal_api_error(&json!({"code": 400, "status": "INVALID_ARGUMENT"})));
        assert!(!is_fatal_api_error(&json!({"code": 429, "status": "RESOURCE_EXHAUSTED"})));
        assert!(!is_fatal_api_error(&json!({"code": 503, "status": "UNAVAILABLE"})));
    }
}


#[cfg(test)]
mod backlog_guard_tests {
    use super::*;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    struct Stalled;
    impl futures_util::Sink<Message> for Stalled {
        type Error = String;
        fn poll_ready(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), String>> {
            Poll::Pending
        }
        fn start_send(self: Pin<&mut Self>, _: Message) -> Result<(), String> {
            Ok(())
        }
        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), String>> {
            Poll::Pending
        }
        fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), String>> {
            Poll::Pending
        }
    }

    #[test]
    fn video_backlog_keeps_only_the_latest_frame() {
        let audio = crate::Shared::new(Arc::new(AtomicU64::new(0)));
        let control = TransportControl::new(
            Arc::new(audio), Arc::new(AtomicBool::new(false)), Instant::now(),
        );
        assert!(control.queue_video(&[0xff, 0xd8, 1, 2, 3, 4, 0xff, 0xd9]));
        assert!(control.queue_video(&[0xff, 0xd8, 9, 2, 3, 4, 0xff, 0xd9]));
        assert_eq!(control.video.take().map(|f| f.bytes[2]), Some(9));
        assert!(control.video.take().is_none());
    }

    #[test]
    fn missing_audio_at_start_does_not_end_the_session() {
        let silent = json!({"type": "audio_unavailable", "message": "audio device failure: Access is denied."});
        assert!(!is_fatal_audio_event(&silent.to_string()));
        assert!(is_fatal_audio_event(&json!({"type": "error", "message": "device lost"}).to_string()));
    }

    #[test]
    fn startup_and_active_transport_share_the_same_cancellation_token() {
        let stopped = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(crate::Shared::new(Arc::new(AtomicU64::new(0))));
        let control = TransportControl::new(shared, Arc::clone(&stopped), Instant::now());

        control.stopped.store(true, Ordering::Release);

        assert!(stopped.load(Ordering::Acquire));
        assert!(Arc::ptr_eq(&control.stopped, &stopped));
    }

    #[tokio::test]
    async fn warm_session_expires_when_audio_activation_is_idle() {
        let (_sender, receiver) = tokio::sync::oneshot::channel::<()>();
        let stopped = AtomicBool::new(false);
        assert!(wait_for_activation(receiver, Duration::from_millis(5), &stopped).await.is_none());
    }

    #[tokio::test]
    async fn consent_revocation_wakes_the_pending_live_startup() {
        let stopped = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(crate::Shared::new(Arc::new(AtomicU64::new(0))));
        let control = TransportControl::new(
            shared, Arc::clone(&stopped), Instant::now(),
        );
        let revoke = Arc::clone(&stopped);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(5)).await;
            revoke.store(true, Ordering::Release);
        });

        tokio::time::timeout(Duration::from_secs(1), wait_for_stopped(&control.stopped))
            .await
            .expect("consent revocation should wake startup");
        assert!(stopped.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn stalled_upload_fails_instead_of_waiting() {
        let sent = send_message(&mut Stalled, Message::Text("x".into())).await;
        assert_eq!(sent, Err("WebSocket send timed out".to_owned()));
    }

    #[test]
    fn tool_responses_are_validated_bounded_and_wrapped_for_the_live_protocol() {
        let control = TransportControl::new(
            Arc::new(crate::Shared::new(Arc::new(AtomicU64::new(0)))),
            Arc::new(AtomicBool::new(false)),
            Instant::now(),
        );
        assert!(!control.queue_tool_response("not json"));
        assert!(!control.queue_tool_response("[]"));
        assert!(!control.queue_tool_response(r#"[{"id":"","name":"a","response":{}}]"#));
        assert!(!control.queue_tool_response(r#"[{"id":"1","name":"a","response":"text"}]"#));
        assert!(control.queue_tool_response(r#"[{"id":"1","name":"desktop_screen","response":{"output":"ok"}}]"#));
        let sent = control.take_tool_response().expect("queued");
        assert_eq!(sent["toolResponse"]["functionResponses"][0]["id"], "1");
        assert!(control.take_tool_response().is_none());
        control.stopped.store(true, Ordering::Release);
        assert!(!control.queue_tool_response(r#"[{"id":"1","name":"a","response":{}}]"#));
    }
}

#[cfg(test)]
mod close_detail_tests {
    use super::close_detail;

    #[test]
    fn keeps_code_and_reason_without_the_api_key() {
        let detail = close_detail(Some((1008, "bad key SECRET\nmore".to_owned())), "SECRET");
        assert_eq!(detail, " (code 1008: bad key [redacted] more)");
        assert_eq!(close_detail(Some((1011, String::new())), "SECRET"), " (code 1011)");
        assert_eq!(close_detail(None, "SECRET"), " (no close code)");
    }
}

#[cfg(test)]
mod startup_budget_tests {
    use super::*;

    #[test]
    fn startup_deadline_caps_each_phase_and_does_not_change_reconnect_policy() {
        let now = Instant::now();
        let deadline = now + Duration::from_secs(40);
        assert_eq!(
            bounded_phase_timeout(now, Some(deadline), CONNECT_TIMEOUT),
            Some(CONNECT_TIMEOUT),
        );
        assert_eq!(
            bounded_phase_timeout(deadline - Duration::from_secs(3), Some(deadline), SETUP_TIMEOUT),
            Some(Duration::from_secs(3)),
        );
        assert_eq!(bounded_phase_timeout(deadline, Some(deadline), CONNECT_TIMEOUT), None);
        assert_eq!(bounded_phase_timeout(now, None, SETUP_TIMEOUT), Some(SETUP_TIMEOUT));
    }

    #[test]
    fn binary_json_frames_are_read_as_text() {
        let frame = Message::Binary(br#"{"setupComplete":{}}"#.to_vec().into());
        assert!(matches!(super::text_frame(frame), Message::Text(t) if t.as_str().contains("setupComplete")));
        assert!(matches!(super::text_frame(Message::Binary(vec![0xff].into())), Message::Binary(_)));
    }

    /// The whole handshake against a local server that answers like Google does: binary JSON.
    #[tokio::test]
    async fn setup_completes_when_the_server_answers_in_binary_frames() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("ws://{}", listener.local_addr().expect("addr"));
        let server = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.expect("accept");
            let mut socket = tokio_tungstenite::accept_async(tcp).await.expect("upgrade");
            let setup = socket.next().await.expect("setup").expect("frame");
            socket.send(Message::Binary(br#"{"setupComplete":{}}"#.to_vec().into())).await.expect("reply");
            setup.into_text().expect("text").to_string()
        });
        let connected = connect_live_endpoint(
            SecretString::new(url), &AtomicBool::new(false), "key",
            &json!({"setup": {"model": "models/m"}}), &mut None, None,
        ).await;
        assert!(connected.is_ok());
        assert!(server.await.expect("server").contains("models/m"));
    }
}

#[cfg(test)]
mod proactive_tests {
    use super::{clean_line, may_react, react_prompt, screen_changed};
    use std::time::Duration;

    #[test]
    fn notes_are_added_only_for_a_known_window_and_stay_quoted() {
        assert!(react_prompt("", "stuck").ends_with("Otherwise stay silent."));
        let prompt = react_prompt("Elden Ring", &clean_line("stuck at \"Margit\"\nsince Friday", 600));
        assert!(prompt.contains("earlier sessions of this game"));
        assert!(prompt.contains("stuck at  Margit  since Friday"), "{prompt}");
        assert!(!react_prompt("Elden Ring", "").contains("earlier sessions"));
    }

    #[test]
    fn reacts_to_a_settled_change_when_nobody_is_talking() {
        let (long, short) = (Duration::from_secs(20), Duration::from_secs(1));
        assert!(screen_changed(0, 100) && screen_changed(100_000, 90_000));
        assert!(!screen_changed(100_000, 101_000));
        assert!(may_react(long, Some(long), false));
        assert!(!may_react(short, Some(long), false));
        assert!(!may_react(long, Some(short), false));
        assert!(!may_react(long, None, false));
        assert!(!may_react(long, Some(long), true));
    }
}

#[cfg(test)]
mod quota_tests {
    use super::is_quota_error;

    #[test]
    fn quota_failures_are_recognised() {
        assert!(is_quota_error("Gemini WebSocket handshake returned HTTP 429"));
        assert!(is_quota_error("close frame (1011: You exceeded your current quota)"));
        assert!(!is_quota_error("WebSocket receive failed"));
    }

    #[test]
    fn a_fresh_session_gets_the_newest_turns() {
        let mut history = std::collections::VecDeque::new();
        for index in 0..20 {
            super::remember_turn(&mut history, "user", &format!("{index} {}", "x".repeat(1_000)));
        }
        assert!(history.len() < 20 && history.back().unwrap().starts_with("user: 19 "));
        let base = serde_json::json!({"setup":{"systemInstruction":{"parts":[{"text":"hi"}]}}});
        let setup = super::setup_with_history(&base, &history);
        assert!(setup["setup"]["systemInstruction"]["parts"][1]["text"].as_str().unwrap().contains("user: 19 "));
    }
}

#[cfg(test)]
mod grounding_tests {
    use super::*;

    #[test]
    fn only_web_links_become_sources() {
        let content = json!({"groundingMetadata": {"groundingChunks": [
            {"web": {"uri": "https://a.example", "title": "A"}},
            {"web": {"uri": "file:///c:/x"}},
            {"retrievedContext": {}}
        ]}});
        assert_eq!(grounding_sources(Some(&content)), vec![json!({"title": "A", "url": "https://a.example"})]);
        assert!(grounding_sources(None).is_empty());
    }
}
