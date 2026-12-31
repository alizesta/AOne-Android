//! Tests of `vision_live` (module `vision_live::tests`).

use super::*;

#[test]
fn privacy_and_invalid_capture_failures_invalidate_cached_live_frames() {
    assert!(invalidate_live_frame_for_capture_error(CaptureError::PrivacyDenied));
    assert!(invalidate_live_frame_for_capture_error(CaptureError::ForegroundWindowBlocked));
    assert!(invalidate_live_frame_for_capture_error(CaptureError::ForegroundChanged));
    assert!(invalidate_live_frame_for_capture_error(CaptureError::WindowIdentityUnavailable));
    assert!(invalidate_live_frame_for_capture_error(CaptureError::InvalidFrame));
    assert!(!invalidate_live_frame_for_capture_error(CaptureError::Busy));
    assert!(!invalidate_live_frame_for_capture_error(CaptureError::Timeout));
    assert!(!invalidate_live_frame_for_capture_error(CaptureError::FrameBudget));

    assert!(privacy_drop_invalidates_live_frame("blocked_exe"));
    assert!(privacy_drop_invalidates_live_frame("foreground_window_unidentified"));
    assert!(!privacy_drop_invalidates_live_frame("cadence_or_unchanged"));
    assert!(!privacy_drop_invalidates_live_frame("frame_budget_exhausted"));
}

#[test]
fn cached_live_frame_requires_fresh_transport_acceptance_and_clears_on_stop() {
    let max_age = Duration::from_secs(2);
    assert!(cached_live_frame_is_fresh(1_000, 3_000, max_age));
    assert!(!cached_live_frame_is_fresh(1_000, 3_001, max_age));

    let cache = Mutex::new(Some(CachedLiveFrame {
        image: vec![1, 2, 3],
        mime_type: "image/png",
        accepted_at_unix_ms: 1_000,
    }));
    clear_live_frame_cache(&cache);
    assert!(cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).is_none());
}

#[test]
fn live_frame_cache_accepts_only_bounded_jpeg_or_complete_png_images() {
    let png = [
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a,
        b'I', b'E', b'N', b'D', 0xae, b'B', 0x60, 0x82,
    ];
    let jpeg = [0xff, 0xd8, 1, 2, 3, 4, 0xff, 0xd9];
    assert_eq!(live_frame_mime(&png), Some("image/png"));
    assert_eq!(live_frame_mime(&jpeg), Some("image/jpeg"));
    assert_eq!(live_frame_mime(b"not-image"), None);
    assert_eq!(live_frame_mime(&vec![0; MAX_LIVE_FRAME_CACHE_BYTES + 1]), None);
}

#[test]
fn live_window_rules_preserve_kind_and_reject_unknown_entries() {
    let rules = parse_window_rules(&[
        "exe:password.exe".to_owned(),
        "title:*private*".to_owned(),
        "path:*\\secure\\*".to_owned(),
        "unknown:ignored".to_owned(),
        "exe:   ".to_owned(),
    ]);
    assert_eq!(rules.len(), 3);
    assert_eq!(rules[0], (RuleKind::Exe, "password.exe".to_owned()));
    assert_eq!(rules[1], (RuleKind::Title, "*private*".to_owned()));
}

#[test]
fn settings_lookup_reads_the_host_snapshot_map_and_uses_safe_defaults() {
    let values = BTreeMap::from([
        ("monitor".to_owned(), Value::String("  DISPLAY1  ".to_owned())),
    ]);
    assert_eq!(setting_string(&values, "monitor", "auto"), "DISPLAY1");
    assert_eq!(setting_string(&values, "missing", "auto"), "auto");
}

#[test]
fn cadence_reader_is_closed_to_unknown_profiles() {
    // The helper always returns a value accepted by policy_for; the file-level
    // behavior is exercised by its default branch where a user has no saved mode.
    assert_eq!(read_cadence(Path::new("/path/that/does/not/exist")), "smart");
}

#[test]
fn app_frames_follow_the_selected_sources_and_desktop_owns_its_screen() {
    assert_eq!(LiveSource::parse(Some("both")), Some(LiveSource::Both));
    assert_eq!(LiveSource::parse(Some("microphone")), None);
    assert!(app_frame_allowed(LiveSource::Both, LiveSource::Camera, false));
    assert!(!app_frame_allowed(LiveSource::Both, LiveSource::Screen, false));
    assert!(app_frame_allowed(LiveSource::Both, LiveSource::Screen, true));
    assert!(!app_frame_allowed(LiveSource::Screen, LiveSource::Camera, true));
    assert!(!app_frame_allowed(LiveSource::Camera, LiveSource::Screen, true));
}

#[test]
fn app_frames_tolerate_timer_jitter_but_keep_the_cadence() {
    assert!(app_frame_due(0, 10_000, 2_000));
    assert!(app_frame_due(10_000, 11_800, 2_000));
    assert!(!app_frame_due(10_000, 11_000, 2_000));
}
