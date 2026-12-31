//! The health check behind Settings → Help: AOne tries its own parts and says which one fails.
//! No screen pixels leave the PC, and a key is only named by its position in the list.
use crate::computer_agent::{BackendSource, KeySource, ScreenSource, ANALYST_MODELS};
use crate::voice_live::{LIVE_FALLBACK_MODELS, PRIMARY_GEMINI_LIVE_MODEL};
use aone_desktop::backend::DesktopBackend;
use aone_desktop::controller::KillSwitch;
use aone_desktop::lease::InputLease;
use aone_ipc::dispatch::Dispatcher;
use aone_providers::computer_use as cu;
use aone_providers::connection_test::{probe, ConnectionProbe};
use aone_providers::credential::ProviderValidation as Validation;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_KEYS: usize = 8;
const CHAT_MODEL: &str = "gemini-3.5-flash-lite";
// The worst case of all parts together stays under the desktop app's 90 s request limit.
const KEY_TIMEOUT: Duration = Duration::from_secs(8);
const CHAT_TIMEOUT: Duration = Duration::from_secs(12);
// Thinking models can need longer than 20 s for one word on a slow connection; consults wait 60 s.
const ANALYST_TIMEOUT: Duration = Duration::from_secs(30);
const LIVE_BUDGET: Duration = Duration::from_secs(25);
const LIVE_TRY: Duration = Duration::from_secs(10);

/// The calls that leave the PC, replaceable in tests.
#[derive(Clone, Copy)]
struct Net {
    key: fn(&str) -> Validation,
    ask: fn(&str, &str, &Value, Duration) -> Result<(), String>,
    live: fn(&str, &str, Duration) -> Result<(), String>,
}

fn check_key(key: &str) -> Validation {
    probe(&ConnectionProbe {
        provider: "google",
        url: "https://generativelanguage.googleapis.com/v1beta/models",
        auth_header: Some(("x-goog-api-key", key)),
        timeout: KEY_TIMEOUT,
        allow_loopback: false,
        allow_public_https: true,
    })
    .validation
}

fn ask_model(key: &str, model: &str, body: &Value, limit: Duration) -> Result<(), String> {
    cu::generate_within(key, model, body, limit)
        .map(|_| ())
        .map_err(|failure| failure.message)
}

fn open_live(key: &str, setup: &str, limit: Duration) -> Result<(), String> {
    aone_voice_live_bridge::probe_live_setup(key, setup, limit)
}

/// Result of one part: status, a code the UI turns into advice, and a technical detail.
type Outcome = (&'static str, &'static str, String);

fn ok(detail: impl Into<String>) -> Outcome {
    ("ok", "", detail.into())
}

fn timed(id: &'static str, run: impl FnOnce() -> Outcome) -> Value {
    let started = Instant::now();
    let (status, code, detail) = run();
    let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    json!({"id": id, "status": status, "code": code, "detail": detail, "ms": ms})
}

#[derive(Clone)]
pub struct Health {
    keys: KeySource,
    screen: ScreenSource,
    pointer: BackendSource,
    controls: Option<Arc<dyn DesktopBackend>>,
    kill: KillSwitch,
    lease: InputLease,
    web_search: Arc<dyn Fn() -> bool + Send + Sync>,
    net: Net,
}

impl Health {
    pub fn new(
        keys: KeySource,
        screen: ScreenSource,
        pointer: BackendSource,
        controls: Option<Arc<dyn DesktopBackend>>,
        kill: KillSwitch,
        lease: InputLease,
        web_search: Arc<dyn Fn() -> bool + Send + Sync>,
    ) -> Self {
        let net = Net {
            key: check_key,
            ask: ask_model,
            live: open_live,
        };
        Self {
            keys,
            screen,
            pointer,
            controls,
            kill,
            lease,
            web_search,
            net,
        }
    }

    pub fn run(&self) -> Value {
        let keys = (self.keys)();
        let mut usable = Vec::new();
        let key_check = timed("keys", || self.keys_check(&keys, &mut usable));
        // The three model calls run side by side, so the whole check takes as long as the slowest.
        let (chat, analyst, live) = std::thread::scope(|scope| {
            let chat = scope.spawn(|| timed("chat", || self.chat_check(&usable)));
            let analyst = scope.spawn(|| timed("analyst", || self.analyst_check(&usable)));
            let live = scope.spawn(|| timed("live", || self.live_check(&usable)));
            let done = |id, handle: std::thread::ScopedJoinHandle<'_, Value>| {
                handle.join().unwrap_or_else(|_| {
                    json!({"id": id, "status": "fail", "code": "", "detail": "the check crashed", "ms": 0})
                })
            };
            (
                done("chat", chat),
                done("analyst", analyst),
                done("live", live),
            )
        });
        let checks = vec![
            key_check,
            chat,
            analyst,
            live,
            timed("screen", || self.screen_check()),
            timed("controls", || self.controls_check()),
            timed("pointer", || self.pointer_check()),
            timed("web_search", || {
                if (self.web_search)() {
                    ok("on")
                } else {
                    ("warn", "search_off", "off".into())
                }
            }),
        ];
        let timings: Vec<Value> = crate::timing::summary()
            .into_iter()
            .map(|step| json!({"name": step.name, "count": step.count, "median_ms": step.median_ms, "max_ms": step.max_ms}))
            .collect();
        json!({"checks": checks, "timings": timings})
    }

    /// Tests every key at once and lists the ones worth using, accepted ones first.
    fn keys_check<'k>(&self, keys: &'k [String], usable: &mut Vec<&'k str>) -> Outcome {
        if keys.is_empty() {
            return ("fail", "no_key", "no Google key is switched on".into());
        }
        let test = self.net.key;
        let states: Vec<Validation> = std::thread::scope(|scope| {
            let running: Vec<_> = keys
                .iter()
                .take(MAX_KEYS)
                .map(|key| scope.spawn(move || test(key)))
                .collect();
            running
                .into_iter()
                .map(|handle| handle.join().unwrap_or(Validation::Unknown))
                .collect()
        });
        let detail = states
            .iter()
            .enumerate()
            .map(|(index, state)| format!("key {}: {}", index + 1, state.code()))
            .collect::<Vec<_>>()
            .join(", ");
        let with = |wanted: Validation| {
            keys.iter()
                .zip(&states)
                .filter(move |(_, state)| **state == wanted)
                .map(|(key, _)| key.as_str())
        };
        usable.extend(with(Validation::Accepted));
        let accepted = usable.len();
        usable.extend(with(Validation::Unknown));
        usable.extend(with(Validation::RateLimited));
        if accepted == states.len() {
            ok(detail)
        } else if accepted > 0 {
            ("warn", "keys_partial", detail)
        } else if states.contains(&Validation::RateLimited) {
            ("warn", "rate_limited", detail)
        } else if states.contains(&Validation::RejectedByProvider) {
            ("fail", "keys_rejected", detail)
        } else {
            ("fail", "network", detail)
        }
    }

    /// First key that gets an answer from `model`, within one time limit for all keys.
    fn ask_any(
        &self,
        usable: &[&str],
        model: &str,
        body: &Value,
        limit: Duration,
    ) -> Result<(), String> {
        let started = Instant::now();
        let mut last = String::from("no usable key");
        for key in usable {
            let Some(left) = limit
                .checked_sub(started.elapsed())
                .filter(|left| !left.is_zero())
            else {
                break;
            };
            match (self.net.ask)(key, model, body, left) {
                Ok(()) => return Ok(()),
                Err(message) => last = message,
            }
        }
        Err(last)
    }

    fn chat_check(&self, usable: &[&str]) -> Outcome {
        if usable.is_empty() {
            return ("skip", "needs_key", String::new());
        }
        let body = json!({"contents": [{"role": "user", "parts": [{"text": "Reply with OK"}]}]});
        match self.ask_any(usable, CHAT_MODEL, &body, CHAT_TIMEOUT) {
            Ok(()) => ok(CHAT_MODEL),
            Err(message) => ("fail", "model_failed", message),
        }
    }

    fn analyst_check(&self, usable: &[&str]) -> Outcome {
        if usable.is_empty() {
            return ("skip", "needs_key", String::new());
        }
        let body = json!({
            "contents": [{"role": "user", "parts": [{"text": "Reply with OK"}]}],
            "generationConfig": {"thinkingConfig": {"thinkingLevel": "LOW"}}
        });
        let mut failures = Vec::new();
        for model in ANALYST_MODELS {
            match self.ask_any(usable, model, &body, ANALYST_TIMEOUT) {
                Ok(()) if failures.is_empty() => return ok(model),
                Ok(()) => {
                    return (
                        "warn",
                        "analyst_fallback",
                        format!("{model} ({})", failures.join("; ")),
                    )
                }
                Err(message) => failures.push(message),
            }
        }
        ("fail", "analyst_failed", failures.join("; "))
    }

    /// Opens a real Live session in the order voice uses: each model with every key.
    fn live_check(&self, usable: &[&str]) -> Outcome {
        if usable.is_empty() {
            return ("skip", "needs_key", String::new());
        }
        let started = Instant::now();
        let mut last = String::new();
        let models = std::iter::once(PRIMARY_GEMINI_LIVE_MODEL).chain(LIVE_FALLBACK_MODELS);
        for (place, model) in models.enumerate() {
            let setup = json!({"setup": {
                "model": format!("models/{model}"),
                "generationConfig": {"responseModalities": ["AUDIO"]}
            }})
            .to_string();
            for key in usable {
                let left = LIVE_BUDGET.saturating_sub(started.elapsed()).min(LIVE_TRY);
                if left < Duration::from_secs(1) {
                    return ("fail", "live_failed", last);
                }
                match (self.net.live)(key, &setup, left) {
                    Ok(()) if place == 0 => return ok(model),
                    Ok(()) => return ("warn", "live_fallback", format!("{model} ({last})")),
                    Err(message) => last = message,
                }
            }
        }
        ("fail", "live_failed", last)
    }

    fn screen_check(&self) -> Outcome {
        match (self.screen)() {
            Ok((png, rect)) => {
                let sent = match crate::capture::jpeg_from_png(&png) {
                    Some(jpeg) => format!("JPEG {} KB", jpeg.len() / 1024),
                    None => format!("PNG {} KB", png.len() / 1024),
                };
                ok(format!(
                    "{}x{}, sent as {sent}",
                    rect.right - rect.left,
                    rect.bottom - rect.top
                ))
            }
            Err(message) => ("fail", "screen_failed", message),
        }
    }

    fn controls_check(&self) -> Outcome {
        let Some(ui) = &self.controls else {
            return ("skip", "windows_only", String::new());
        };
        match ui.foreground().and_then(|window| ui.snapshot(&window, 200)) {
            Ok(elements) if elements.is_empty() => ("warn", "controls_empty", "0 controls".into()),
            Ok(elements) => ok(format!("{} controls", elements.len())),
            Err(error) => ("fail", "controls_failed", format!("{error:?}")),
        }
    }

    /// Moves the pointer a few pixels and back; nothing is pressed.
    fn pointer_check(&self) -> Outcome {
        if self.kill.tripped() {
            return ("fail", "kill_switch", "emergency stop is on".into());
        }
        let Ok(_input) = self.lease.try_acquire("health check") else {
            return ("skip", "input_busy", String::new());
        };
        let Some(pointer) = (self.pointer)() else {
            return ("skip", "windows_only", String::new());
        };
        let nudge = || -> Result<bool, aone_desktop::backend::BackendError> {
            let (x, y) = pointer.cursor_position()?;
            let to = if x + 6 < pointer.screen_bounds()?.right {
                x + 6
            } else {
                x - 6
            };
            pointer.move_to(to, y)?;
            std::thread::sleep(Duration::from_millis(30));
            let seen = pointer.cursor_position()?;
            // Refused if the owner has just moved the mouse; it then stays where they put it.
            let _ = pointer.move_to(x, y);
            Ok(seen.0.abs_diff(to) <= 1 && seen.1.abs_diff(y) <= 1)
        };
        match nudge() {
            Ok(true) => ok("moved and returned"),
            Ok(false) => (
                "warn",
                "pointer_moved",
                "the pointer did not land where asked".into(),
            ),
            Err(error) => ("fail", "pointer_failed", format!("{error:?}")),
        }
    }
}

pub fn register(dispatcher: &mut Dispatcher, health: Health) -> Result<(), String> {
    dispatcher.register("health.check", Box::new(move |_| Ok(health.run())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aone_desktop::backend::{BackendError, Rect};
    use aone_desktop::dpi::ScreenRect;
    use aone_desktop::raw::{MouseButton, ScreenBackend};
    use std::sync::Mutex;

    struct Pointer(Mutex<Vec<(i32, i32)>>);
    impl ScreenBackend for Pointer {
        fn screen_bounds(&self) -> Result<Rect, BackendError> {
            Ok(Rect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            })
        }
        fn cursor_position(&self) -> Result<(i32, i32), BackendError> {
            Ok(*self.0.lock().unwrap().last().unwrap())
        }
        fn move_to(&self, x: i32, y: i32) -> Result<(), BackendError> {
            self.0.lock().unwrap().push((x, y));
            Ok(())
        }
        fn click_at(&self, _: i32, _: i32, _: MouseButton, _: u8) -> Result<(), BackendError> {
            panic!("the health check never clicks")
        }
        fn drag(&self, _: (i32, i32), _: (i32, i32)) -> Result<(), BackendError> {
            panic!("the health check never drags")
        }
        fn chord(&self, _: &[String]) -> Result<(), BackendError> {
            panic!("the health check never types")
        }
        fn type_text(&self, _: &str) -> Result<(), BackendError> {
            panic!("the health check never types")
        }
        fn release_all(&self) -> Result<(), BackendError> {
            Ok(())
        }
    }

    fn health(keys: &[&str], pointer: Arc<Pointer>, net: Net) -> Health {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
        let mut health = Health::new(
            Arc::new(move || keys.clone()),
            Arc::new(|| {
                Ok((
                    vec![0; 2048],
                    ScreenRect {
                        left: 0,
                        top: 0,
                        right: 1920,
                        bottom: 1080,
                    },
                ))
            }),
            Arc::new(move || Some(pointer.clone() as Arc<dyn ScreenBackend>)),
            None,
            KillSwitch::default(),
            InputLease::default(),
            Arc::new(|| false),
        );
        health.net = net;
        health
    }

    fn part<'a>(report: &'a Value, id: &str) -> (&'a str, &'a str, &'a str) {
        let check = report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap();
        (
            check["status"].as_str().unwrap(),
            check["code"].as_str().unwrap(),
            check["detail"].as_str().unwrap(),
        )
    }

    fn some_fail() -> Net {
        Net {
            key: |key| {
                if key == "good" {
                    Validation::Accepted
                } else {
                    Validation::RejectedByProvider
                }
            },
            ask: |key, _, _, _| {
                if key == "good" {
                    Ok(())
                } else {
                    Err("HTTP 403".into())
                }
            },
            live: |_, setup, _| {
                if setup.contains("gemini-4-live") {
                    Err("quota".into())
                } else {
                    Ok(())
                }
            },
        }
    }

    #[test]
    fn each_part_reports_and_keys_are_named_only_by_position() {
        let pointer = Arc::new(Pointer(Mutex::new(vec![(100, 100)])));
        let report = health(&["bad-secret", "good"], pointer.clone(), some_fail()).run();
        assert_eq!(
            part(&report, "keys"),
            (
                "warn",
                "keys_partial",
                "key 1: rejected_by_provider, key 2: accepted"
            )
        );
        assert_eq!(part(&report, "chat").0, "ok");
        assert_eq!(part(&report, "analyst"), ("ok", "", "gemini-helium"));
        assert_eq!(
            part(&report, "live"),
            ("warn", "live_fallback", "gemini-live-1 (quota)")
        );
        assert_eq!(
            part(&report, "screen"),
            ("ok", "", "1920x1080, sent as PNG 2 KB")
        );
        assert_eq!(part(&report, "controls").0, "skip");
        assert_eq!(part(&report, "pointer").0, "ok");
        assert_eq!(part(&report, "web_search"), ("warn", "search_off", "off"));
        assert_eq!(
            *pointer.0.lock().unwrap(),
            [(100, 100), (106, 100), (100, 100)]
        );
        assert!(!report.to_string().contains("bad-secret"));
    }

    #[test]
    fn without_a_key_the_model_parts_are_skipped_and_the_local_ones_still_run() {
        let pointer = Arc::new(Pointer(Mutex::new(vec![(1915, 5)])));
        let report = health(&[], pointer.clone(), some_fail()).run();
        assert_eq!(part(&report, "keys").1, "no_key");
        for id in ["chat", "analyst", "live"] {
            assert_eq!(part(&report, id), ("skip", "needs_key", ""));
        }
        assert_eq!(part(&report, "pointer").0, "ok");
        assert_eq!(
            pointer.0.lock().unwrap()[1],
            (1909, 5),
            "nudges inward at the right edge"
        );
    }
}
