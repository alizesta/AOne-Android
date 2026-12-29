//! Local ASR model installer: downloads the two known Hugging Face repos into the HF-cache layout
//! that `resolve_asr_model_with_cache` already reads. https only, host allowlist, cancellable.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Minimal process-exit observation used by the voice worker lifecycle; independent of Kode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessExitKind {
    ChildProcess,
    NativeWorker,
}

pub type ProcessExitObserver =
    Arc<dyn Fn(ProcessExitKind, &'static str, Option<i32>) + Send + Sync + 'static>;

const DOWNLOAD_CONNECT_TIMEOUT_DEFAULT_SECS: u64 = 10;
const DOWNLOAD_CONNECT_TIMEOUT_MIN_SECS: u64 = 2;
const DOWNLOAD_CONNECT_TIMEOUT_MAX_SECS: u64 = 60;
const DOWNLOAD_READ_TIMEOUT_DEFAULT_SECS: u64 = 30;
const DOWNLOAD_READ_TIMEOUT_MIN_SECS: u64 = 5;
const DOWNLOAD_READ_TIMEOUT_MAX_SECS: u64 = 180;
/// Absolute caps independent of the idle timeout so a slow-drip server cannot hold an install forever.
const DOWNLOAD_FILE_DEADLINE: Duration = Duration::from_secs(2 * 60 * 60);
const INSTALL_TOTAL_DEADLINE: Duration = Duration::from_secs(3 * 60 * 60);
/// Socket read slice: cancel and deadlines are re-checked at least this often during a blocked read.
const READ_POLL_SLICE: Duration = Duration::from_millis(500);

/// The connect timeout bounds DNS/TCP/TLS connection establishment per request.
fn download_connect_timeout_secs(value: Option<&str>) -> u64 {
    value
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(DOWNLOAD_CONNECT_TIMEOUT_DEFAULT_SECS)
        .clamp(DOWNLOAD_CONNECT_TIMEOUT_MIN_SECS, DOWNLOAD_CONNECT_TIMEOUT_MAX_SECS)
}

fn download_connect_timeout() -> Duration {
    Duration::from_secs(download_connect_timeout_secs(
        std::env::var("KIRA_MODEL_DOWNLOAD_CONNECT_TIMEOUT_SECS").ok().as_deref(),
    ))
}

/// The read timeout is an idle-read deadline, not a total download deadline.
/// It is configurable for slow/remote model mirrors and bounded against infinite waits.
fn download_read_timeout_secs(value: Option<&str>) -> u64 {
    value
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(DOWNLOAD_READ_TIMEOUT_DEFAULT_SECS)
        .clamp(DOWNLOAD_READ_TIMEOUT_MIN_SECS, DOWNLOAD_READ_TIMEOUT_MAX_SECS)
}

fn download_read_timeout() -> Duration {
    Duration::from_secs(download_read_timeout_secs(
        std::env::var("KIRA_MODEL_DOWNLOAD_READ_TIMEOUT_SECS").ok().as_deref(),
    ))
}

pub const INT8_REPO: &str = "SajjadMajdi/shenava-koochik-fa-int8";
pub const FP32_REPO: &str = "Reza2kn/Shenava-Koochik-v1.0-sherpa-onnx";
const REVISION: &str = "main-kira";
const MAX_FILE_BYTES: u64 = 1_500_000_000;

pub fn files_for(repo: &str) -> Option<[&'static str; 2]> {
    match repo {
        INT8_REPO => Some(["model.int8.onnx", "tokens.txt"]),
        FP32_REPO => Some(["model.onnx", "tokens.txt"]),
        _ => None,
    }
}

pub fn host_allowed(host: &str) -> bool {
    host == "huggingface.co" || host.ends_with(".huggingface.co") || host == "hf.co" || host.ends_with(".hf.co")
}

fn allowed_url(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .map(|authority| !authority.contains('@') && host_allowed(authority.split(':').next().unwrap_or("")))
        .unwrap_or(false)
}

#[derive(Clone, Default)]
pub struct InstallState {
    pub running: Arc<AtomicBool>,
    pub cancel: Arc<AtomicBool>,
    pub last: Arc<Mutex<String>>, // "", "completed", "failed", "cancelled"
}

impl InstallState {
    pub fn status(&self) -> (bool, String) {
        (
            self.running.load(Ordering::SeqCst),
            self.last.lock().map(|g| g.clone()).unwrap_or_default(),
        )
    }
}

/// Host-owned registry of voice background workers (model install, file transcription). Shutdown
/// cancels every task and joins them within a grace period, so none outlives the Host (BUG-089).
#[derive(Clone, Default)]
pub struct VoiceTaskRegistry {
    inner: Arc<RegistryInner>,
}

#[derive(Default)]
struct RegistryInner {
    closed: AtomicBool,
    tasks: Mutex<Vec<(Arc<AtomicBool>, std::thread::JoinHandle<()>)>>,
}

impl VoiceTaskRegistry {
    /// Starts `work` on a named thread owned by the registry. `cancel` is raised on shutdown.
    /// Refused (false) once shutdown has begun or the thread cannot be created.
    pub fn spawn(&self, name: &str, cancel: Arc<AtomicBool>, work: impl FnOnce() + Send + 'static) -> bool {
        let mut tasks = self.inner.tasks.lock().unwrap_or_else(|p| p.into_inner());
        if self.inner.closed.load(Ordering::SeqCst) {
            return false;
        }
        tasks.retain(|(_, handle)| !handle.is_finished());
        match std::thread::Builder::new().name(name.to_owned()).spawn(work) {
            Ok(handle) => {
                tasks.push((cancel, handle));
                true
            }
            Err(_) => false,
        }
    }

    pub fn live_tasks(&self) -> usize {
        let tasks = self.inner.tasks.lock().unwrap_or_else(|p| p.into_inner());
        tasks.iter().filter(|(_, handle)| !handle.is_finished()).count()
    }

    /// Cancels every task, then joins them until `grace` elapses. Returns true when all finished.
    pub fn shutdown(&self, grace: Duration) -> bool {
        let drained = {
            let mut tasks = self.inner.tasks.lock().unwrap_or_else(|p| p.into_inner());
            self.inner.closed.store(true, Ordering::SeqCst);
            for (cancel, _) in tasks.iter() {
                cancel.store(true, Ordering::SeqCst);
            }
            std::mem::take(&mut *tasks)
        };
        let deadline = Instant::now() + grace;
        let mut all = true;
        for (_, handle) in drained {
            while !handle.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            if handle.is_finished() {
                let _ = handle.join();
            } else {
                all = false;
            }
        }
        all
    }
}

pub fn snapshot_dir(cache: &Path, repo: &str) -> PathBuf {
    cache.join(format!("models--{}", repo.replace('/', "--"))).join("snapshots").join(REVISION)
}

fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(download_connect_timeout())
        // Also covers the wait for the response headers, so it must not be the short poll slice.
        .timeout_read(download_read_timeout())
        .build()
}

/// Reads on a helper thread and reports `TimedOut` every poll slice while nothing arrives, so
/// cancel and the deadlines are still seen during a stall.
struct SlicedReader {
    chunks: std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>,
    pending: std::io::Cursor<Vec<u8>>,
    finished: bool,
}

impl SlicedReader {
    fn new(mut source: impl Read + Send + 'static) -> Self {
        let (send, chunks) = std::sync::mpsc::sync_channel(2);
        // Ends by itself: on end of stream, on error, or once the receiver is gone.
        std::thread::spawn(move || loop {
            let mut buf = vec![0u8; 64 * 1024];
            let result = source.read(&mut buf).map(|n| {
                buf.truncate(n);
                buf
            });
            let last = !matches!(&result, Ok(chunk) if !chunk.is_empty());
            if send.send(result).is_err() || last {
                break;
            }
        });
        Self { chunks, pending: Default::default(), finished: false }
    }
}

impl Read for SlicedReader {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        use std::sync::mpsc::RecvTimeoutError;
        loop {
            let n = self.pending.read(out)?;
            if n > 0 || self.finished {
                return Ok(n);
            }
            match self.chunks.recv_timeout(READ_POLL_SLICE) {
                Ok(Ok(chunk)) => {
                    self.finished = chunk.is_empty();
                    self.pending = std::io::Cursor::new(chunk);
                }
                // A socket timeout on the helper means the stall outlived the read limit.
                Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(std::io::ErrorKind::ConnectionAborted.into())
                }
                Err(RecvTimeoutError::Timeout) => return Err(std::io::ErrorKind::TimedOut.into()),
            }
        }
    }
}

fn download(url: &str, dest: &Path, cancel: &AtomicBool, deadline: Instant) -> Result<(), String> {
    let agent = download_agent();
    let mut current = url.to_owned();
    let mut response = None;
    for _ in 0..6 {
        if !allowed_url(&current) {
            return Err("blocked_host".into());
        }
        if cancel.load(Ordering::SeqCst) {
            return Err("cancelled".into());
        }
        if Instant::now() >= deadline {
            return Err("timeout".into());
        }
        match agent.get(&current).call() {
            Ok(r) if (300..400).contains(&r.status()) => {
                let next = r.header("location").ok_or("bad_redirect")?;
                current = if next.starts_with("https://") {
                    next.to_owned()
                } else if let Some(rest) = next.strip_prefix('/') {
                    let origin = current.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
                    format!("{origin}/{rest}")
                } else {
                    return Err("bad_redirect".into());
                };
            }
            Ok(r) => {
                response = Some(r);
                break;
            }
            Err(ureq::Error::Status(code, r)) if (300..400).contains(&code) => {
                let next = r.header("location").ok_or("bad_redirect")?.to_owned();
                current = if next.starts_with("https://") { next } else { return Err("bad_redirect".into()) };
            }
            Err(_) => return Err("download_failed".into()),
        }
    }
    let response = response.ok_or("too_many_redirects")?;
    let part = dest.with_extension("part");
    let mut file = fs::File::create(&part).map_err(|_| "io_error".to_owned())?;
    let total = match copy_with_limits(
        &mut SlicedReader::new(response.into_reader()),
        &mut file,
        cancel,
        deadline,
        download_read_timeout(),
    ) {
        Ok(total) => total,
        Err(error) => {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err(error);
        }
    };
    file.flush().map_err(|_| "io_error".to_owned())?;
    drop(file);
    if total == 0 {
        let _ = fs::remove_file(&part);
        return Err("empty".into());
    }
    fs::rename(&part, dest).map_err(|_| "io_error".to_owned())
}

/// Copy with cancel and absolute-deadline checks between short read slices. A socket read
/// timeout only means "no data this slice": it counts toward the idle limit, not as failure.
fn copy_with_limits(
    reader: &mut dyn Read,
    file: &mut dyn Write,
    cancel: &AtomicBool,
    deadline: Instant,
    idle_limit: Duration,
) -> Result<u64, String> {
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    let mut last_progress = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err("cancelled".into());
        }
        if Instant::now() >= deadline {
            return Err("timeout".into());
        }
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                ) =>
            {
                if last_progress.elapsed() >= idle_limit {
                    return Err("download_failed".into());
                }
                continue;
            }
            Err(_) => return Err("download_failed".into()),
        };
        if n == 0 {
            return Ok(total);
        }
        last_progress = Instant::now();
        total += n as u64;
        if total > MAX_FILE_BYTES {
            return Err("too_large".into());
        }
        file.write_all(&buf[..n]).map_err(|_| "io_error".to_owned())?;
    }
}

/// Blocking install of one repo; returns a short outcome code.
pub fn install(repo: &str, cache: &Path, base_url: &str, cancel: &AtomicBool) -> Result<(), String> {
    let files = files_for(repo).ok_or("unknown_model")?;
    let dir = snapshot_dir(cache, repo);
    fs::create_dir_all(&dir).map_err(|_| "io_error".to_owned())?;
    let install_deadline = Instant::now() + INSTALL_TOTAL_DEADLINE;
    for name in files {
        let dest = dir.join(name);
        if dest.is_file() {
            continue;
        }
        let deadline = (Instant::now() + DOWNLOAD_FILE_DEADLINE).min(install_deadline);
        download(&format!("{base_url}/{repo}/resolve/main/{name}"), &dest, cancel, deadline)?;
    }
    Ok(())
}

pub fn start(state: &InstallState, repo: String, cache: PathBuf, events: VoiceTaskEvents) -> bool {
    start_with_crash_evidence(state, repo, cache, events, None)
}

pub fn start_with_crash_evidence(
    state: &InstallState,
    repo: String,
    cache: PathBuf,
    events: VoiceTaskEvents,
    crash_evidence: Option<aone_app::crash_evidence::CrashEvidenceHandle>,
) -> bool {
    start_registered(state, repo, cache, events, crash_evidence, &VoiceTaskRegistry::default())
}

pub fn start_registered(
    state: &InstallState,
    repo: String,
    cache: PathBuf,
    events: VoiceTaskEvents,
    crash_evidence: Option<aone_app::crash_evidence::CrashEvidenceHandle>,
    tasks: &VoiceTaskRegistry,
) -> bool {
    if state.running.swap(true, Ordering::SeqCst) {
        return false;
    }
    state.cancel.store(false, Ordering::SeqCst);
    if let Ok(mut last) = state.last.lock() {
        last.clear();
    }
    let st = state.clone();
    events.push("ModelInstallStarted", serde_json::json!({"engine_id":"shenava","model_id":repo}));
    let started = tasks.spawn("aone-model-install", state.cancel.clone(), move || {
            let _exit_guard = ModelInstallExitGuard(crash_evidence);
            let result = install(&repo, &cache, "https://huggingface.co", &st.cancel);
            let code = match result {
                Ok(()) => "completed".to_owned(),
                Err(e) if e == "cancelled" => "cancelled".to_owned(),
                Err(_) => "failed".to_owned(),
            };
            let kind = match code.as_str() {
                "completed" => "ModelInstallCompleted",
                _ => "ModelInstallFailed",
            };
            events.push(kind, serde_json::json!({"engine_id":"shenava","model_id":repo,"cancelled":code=="cancelled","ready":code=="completed","message":format!("ASR model installation {code}")}));
            if let Ok(mut last) = st.last.lock() {
                *last = code;
            }
            st.running.store(false, Ordering::SeqCst);
    });
    if !started {
        state.running.store(false, Ordering::SeqCst);
    }
    started
}

struct ModelInstallExitGuard(Option<aone_app::crash_evidence::CrashEvidenceHandle>);

impl Drop for ModelInstallExitGuard {
    fn drop(&mut self) {
        if let Some(exit_code) = aone_app::crash_evidence::abnormal_worker_exit(std::thread::panicking(), None) {
            if let Some(evidence) = &self.0 {
                let _ = evidence.try_record_worker_exit("model_install_worker", Some(exit_code));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn model_download_connect_timeout_is_configurable_and_bounded() {
        assert_eq!(super::download_connect_timeout_secs(None), super::DOWNLOAD_CONNECT_TIMEOUT_DEFAULT_SECS);
        assert_eq!(super::download_connect_timeout_secs(Some("15")), 15);
        assert_eq!(super::download_connect_timeout_secs(Some("1")), super::DOWNLOAD_CONNECT_TIMEOUT_MIN_SECS);
        assert_eq!(super::download_connect_timeout_secs(Some("9999")), super::DOWNLOAD_CONNECT_TIMEOUT_MAX_SECS);
        assert_eq!(super::download_connect_timeout_secs(Some("invalid")), super::DOWNLOAD_CONNECT_TIMEOUT_DEFAULT_SECS);
    }

    #[test]
    fn model_download_read_timeout_is_configurable_and_bounded() {
        assert_eq!(super::download_read_timeout_secs(None), super::DOWNLOAD_READ_TIMEOUT_DEFAULT_SECS);
        assert_eq!(super::download_read_timeout_secs(Some("15")), 15);
        assert_eq!(super::download_read_timeout_secs(Some("1")), super::DOWNLOAD_READ_TIMEOUT_MIN_SECS);
        assert_eq!(super::download_read_timeout_secs(Some("9999")), super::DOWNLOAD_READ_TIMEOUT_MAX_SECS);
        assert_eq!(super::download_read_timeout_secs(Some("invalid")), super::DOWNLOAD_READ_TIMEOUT_DEFAULT_SECS);
    }


    use super::*;

    #[test]
    fn only_https_hf_hosts_pass() {
        assert!(allowed_url("https://huggingface.co/a/b"));
        assert!(allowed_url("https://cas-bridge.xethub.hf.co/x"));
        assert!(!allowed_url("http://huggingface.co/a"));
        assert!(!allowed_url("https://evilhuggingface.co/a"));
        assert!(!allowed_url("https://huggingface.co@evil.com/a"));
        assert!(!allowed_url("https://127.0.0.1/a"));
    }

    #[test]
    fn unknown_repo_is_refused_and_layout_matches_resolver() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(install("x/y", d.path(), "https://huggingface.co", &AtomicBool::new(false)), Err("unknown_model".into()));
        assert!(snapshot_dir(d.path(), INT8_REPO).ends_with("models--SajjadMajdi--shenava-koochik-fa-int8/snapshots/main-kira"));
    }

    struct Drip {
        sent: usize,
    }
    impl Read for Drip {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(Duration::from_millis(20));
            self.sent += 1;
            buf[0] = b'x';
            Ok(1)
        }
    }

    struct Stalled;
    impl Read for Stalled {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(Duration::from_millis(20));
            Err(std::io::ErrorKind::TimedOut.into())
        }
    }

    #[test]
    fn slow_drip_stops_at_the_total_deadline() {
        let started = Instant::now();
        let r = copy_with_limits(
            &mut Drip { sent: 0 },
            &mut Vec::new(),
            &AtomicBool::new(false),
            Instant::now() + Duration::from_millis(200),
            Duration::from_secs(30),
        );
        assert_eq!(r, Err("timeout".into()));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn cancel_is_seen_while_reads_are_timing_out() {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::SeqCst);
        });
        let started = Instant::now();
        let r = copy_with_limits(
            &mut Stalled,
            &mut Vec::new(),
            &cancel,
            Instant::now() + Duration::from_secs(60),
            Duration::from_secs(60),
        );
        assert_eq!(r, Err("cancelled".into()));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn idle_limit_still_fails_a_stalled_download() {
        let r = copy_with_limits(
            &mut Stalled,
            &mut Vec::new(),
            &AtomicBool::new(false),
            Instant::now() + Duration::from_secs(60),
            Duration::from_millis(100),
        );
        assert_eq!(r, Err("download_failed".into()));
    }

    #[test]
    fn cancel_before_start_downloads_nothing() {
        let d = tempfile::tempdir().unwrap();
        let r = install(INT8_REPO, d.path(), "http://127.0.0.1:9", &AtomicBool::new(true));
        assert!(r.is_err());
    }
}

// ---- Voice task events (install / file transcription), merged into `voice.events` ----

#[derive(Clone, Default)]
pub struct VoiceTaskEvents(Arc<Mutex<Vec<serde_json::Value>>>);

impl VoiceTaskEvents {
    pub fn push(&self, kind: &str, details: serde_json::Value) {
        if let Ok(mut q) = self.0.lock() {
            if q.len() >= 64 {
                q.remove(0);
            }
            q.push(serde_json::json!({"kind": kind, "details": details}));
        }
    }
    pub fn drain(&self, limit: usize) -> Vec<serde_json::Value> {
        match self.0.lock() {
            Ok(mut q) => {
                let n = limit.min(q.len());
                q.drain(..n).collect()
            }
            Err(_) => Vec::new(),
        }
    }
}

/// Decodes a RIFF/WAVE file (PCM 8/16/24/32-bit or float32) to mono f32 at 16 kHz.
pub fn decode_wav_16k_mono(bytes: &[u8]) -> Result<Vec<f32>, &'static str> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not_wav");
    }
    let (mut fmt, mut data): (Option<(u16, u16, u32, u16)>, Option<&[u8]>) = (None, None);
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        let body = pos + 8;
        let end = body.saturating_add(size).min(bytes.len());
        if id == b"fmt " && end - body >= 16 {
            let b = &bytes[body..end];
            fmt = Some((
                u16::from_le_bytes([b[0], b[1]]),
                u16::from_le_bytes([b[2], b[3]]),
                u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
                u16::from_le_bytes([b[14], b[15]]),
            ));
        } else if id == b"data" {
            data = Some(&bytes[body..end]);
        }
        pos = body.saturating_add(size).saturating_add(size & 1);
    }
    let (tag, channels, rate, bits) = fmt.ok_or("bad_format")?;
    let data = data.ok_or("bad_format")?;
    let channels = channels as usize;
    if channels == 0 || channels > 8 || rate < 8000 || rate > 192_000 {
        return Err("bad_format");
    }
    let width = (bits / 8) as usize;
    let sample = |c: &[u8]| -> Option<f32> {
        Some(match (tag, bits) {
            (1, 8) => (c[0] as f32 - 128.0) / 128.0,
            (1, 16) => i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0,
            (1, 24) => (((c[0] as i32) << 8 | (c[1] as i32) << 16 | (c[2] as i32) << 24) >> 8) as f32 / 8_388_608.0,
            (1, 32) => i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0,
            (3, 32) => f32::from_le_bytes([c[0], c[1], c[2], c[3]]),
            _ => return None,
        })
    };
    if width == 0 || width > 4 {
        return Err("unsupported_format");
    }
    let frame = width * channels;
    let mut mono = Vec::with_capacity(data.len() / frame);
    for f in data.chunks_exact(frame) {
        let mut sum = 0.0f32;
        for ch in 0..channels {
            sum += sample(&f[ch * width..(ch + 1) * width]).ok_or("unsupported_format")?;
        }
        let v = sum / channels as f32;
        mono.push(if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 });
    }
    if mono.is_empty() {
        return Err("empty");
    }
    if rate == 16_000 {
        return Ok(mono);
    }
    let ratio = rate as f64 / 16_000.0;
    let out_len = (mono.len() as f64 / ratio) as usize;
    Ok((0..out_len)
        .map(|i| {
            let x = i as f64 * ratio;
            let i0 = x as usize;
            let i1 = (i0 + 1).min(mono.len() - 1);
            let t = (x - i0 as f64) as f32;
            mono[i0] * (1.0 - t) + mono[i1] * t
        })
        .collect())
}

/// Runs the isolated ASR host once over `samples` (split in 25 s chunks) and joins the text.
pub fn transcribe_with_host(
    host: &Path,
    model: &Path,
    tokens: &Path,
    samples: &[f32],
    timeout_secs: u64,
) -> Result<String, String> {
    transcribe_with_host_and_exit_observer(
        host,
        model,
        tokens,
        samples,
        timeout_secs,
        Arc::new(|_, _, _| {}),
    )
}

fn report_transcription_exit(
    observer: &ProcessExitObserver,
    kind: ProcessExitKind,
    name: &'static str,
    code: Option<i32>,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        observer(kind, name, code);
    }));
}

struct TranscriptionReaderExitGuard(ProcessExitObserver);

impl Drop for TranscriptionReaderExitGuard {
    fn drop(&mut self) {
        report_transcription_exit(
            &self.0,
            ProcessExitKind::NativeWorker,
            "file_asr_stdout_reader",
            None,
        );
    }
}

fn stop_transcription_child(
    child: &mut std::process::Child,
    observer: &ProcessExitObserver,
) {
    let status = match child.try_wait() {
        Ok(Some(status)) => Some(status),
        Ok(None) | Err(_) => {
            let _ = child.kill();
            child.wait().ok()
        }
    };
    if !status.is_some_and(|status| status.success()) {
        report_transcription_exit(
            observer,
            ProcessExitKind::ChildProcess,
            "file_asr_host",
            status.and_then(|status| status.code()),
        );
    }
}

pub fn transcribe_with_host_and_exit_observer(
    host: &Path,
    model: &Path,
    tokens: &Path,
    samples: &[f32],
    timeout_secs: u64,
    observer: ProcessExitObserver,
) -> Result<String, String> {
    transcribe_cancellable(host, model, tokens, samples, timeout_secs, observer, &AtomicBool::new(false))
}

/// Waits for one host line in short slices so `cancel` is honoured while the ASR host is silent.
fn recv_line(
    rx: &std::sync::mpsc::Receiver<String>,
    wait: Duration,
    cancel: &AtomicBool,
) -> Result<String, String> {
    let deadline = Instant::now() + wait;
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err("cancelled".to_owned());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("host_timeout".to_owned());
        }
        match rx.recv_timeout(left.min(Duration::from_millis(100))) {
            Ok(line) => return Ok(line),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return Err("host_timeout".to_owned()),
        }
    }
}

pub fn transcribe_cancellable(
    host: &Path,
    model: &Path,
    tokens: &Path,
    samples: &[f32],
    timeout_secs: u64,
    observer: ProcessExitObserver,
    cancel: &AtomicBool,
) -> Result<String, String> {
    AsrHostSession::spawn(host, model, tokens, observer)?
        .transcribe(samples, Duration::from_secs(timeout_secs), cancel)
}

/// Longest audio the host accepts in one request (25 s at 16 kHz).
const MAX_CHUNK_SAMPLES: usize = 16_000 * 25;

/// One running ASR host process. It loads the model as soon as it starts; dropping it stops the process.
pub struct AsrHostSession {
    child: std::process::Child,
    stdin: Option<std::process::ChildStdin>,
    lines: std::sync::mpsc::Receiver<String>,
    reader: Option<std::thread::JoinHandle<()>>,
    observer: ProcessExitObserver,
    ready: bool,
    jobs: u64,
}

impl AsrHostSession {
    pub fn spawn(host: &Path, model: &Path, tokens: &Path, observer: ProcessExitObserver) -> Result<Self, String> {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        let mut command = Command::new(host);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let mut child = command
            .arg("--model").arg(model).arg("--tokens").arg(tokens).arg("--threads").arg("4")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn().map_err(|_| "host_spawn_failed".to_owned())?;
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
        let (tx, lines) = std::sync::mpsc::channel::<String>();
        // From here on, any early return drops the session and stops the child.
        let mut session = Self { child, stdin, lines, reader: None, observer, ready: false, jobs: 0 };
        let stdout = stdout.ok_or_else(|| "host_io".to_owned())?;
        let reader_observer = Arc::clone(&session.observer);
        let reader = std::thread::Builder::new()
            .name("aone-file-asr-stdout".to_owned())
            .spawn(move || {
                let _exit_guard = TranscriptionReaderExitGuard(reader_observer);
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if tx.send(line).is_err() {
                        break;
                    }
                }
            })
            .map_err(|_| "host_io".to_owned())?;
        session.reader = Some(reader);
        Ok(session)
    }

    fn reply(&self, wait: Duration, cancel: &AtomicBool) -> Result<serde_json::Value, String> {
        let line = recv_line(&self.lines, wait, cancel)?;
        serde_json::from_str(&line).map_err(|_| "protocol_error".to_owned())
    }

    /// Transcribes 16 kHz mono audio of any length.
    pub fn transcribe(&mut self, samples: &[f32], wait: Duration, cancel: &AtomicBool) -> Result<String, String> {
        if !self.ready {
            if self.reply(wait, cancel)?["ok"] != true {
                return Err("host_not_ready".into());
            }
            self.ready = true;
        }
        let mut parts = Vec::new();
        for chunk in split_at_quiet(samples, MAX_CHUNK_SAMPLES) {
            self.jobs += 1;
            let request = serde_json::json!({"op":"transcribe","job_id":self.jobs,"turn_epoch":1,"sample_rate":16000,"samples":chunk});
            let stdin = self.stdin.as_mut().ok_or_else(|| "host_io".to_owned())?;
            writeln!(stdin, "{request}").and_then(|()| stdin.flush()).map_err(|_| "host_io".to_owned())?;
            let reply = self.reply(wait, cancel)?;
            if reply["ok"] != true {
                return Err("transcription_failed".into());
            }
            if let Some(text) = reply["text"].as_str().map(str::trim).filter(|text| !text.is_empty()) {
                parts.push(text.to_owned());
            }
        }
        Ok(parts.join(" "))
    }
}

impl Drop for AsrHostSession {
    fn drop(&mut self) {
        if let Some(mut stdin) = self.stdin.take() {
            let _ = writeln!(stdin, "{{\"op\":\"shutdown\"}}");
        }
        // Give the host a moment to leave by itself so a normal finish is not seen as a killed process.
        for _ in 0..50 {
            if !matches!(self.child.try_wait(), Ok(None)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        stop_transcription_child(&mut self.child, &self.observer);
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

/// Cuts 16 kHz audio into pieces of at most `max` samples, each break placed in the quietest 100 ms of the
/// last five seconds before the limit so that a word is not split in two.
pub fn split_at_quiet(mut samples: &[f32], max: usize) -> Vec<&[f32]> {
    let window = max.clamp(1, 1_600);
    let energy = |start: usize, audio: &[f32]| audio[start..start + window].iter().map(|s| s * s).sum::<f32>();
    let mut parts = Vec::new();
    while samples.len() > max.max(1) {
        let cut = (max.saturating_sub(5 * 16_000)..=max.saturating_sub(window))
            .step_by(window)
            .min_by(|&a, &b| energy(a, samples).total_cmp(&energy(b, samples)))
            .map_or(max, |start| start + window / 2)
            .max(1);
        let (part, rest) = samples.split_at(cut);
        parts.push(part);
        samples = rest;
    }
    if !samples.is_empty() {
        parts.push(samples);
    }
    parts
}

#[cfg(test)]
mod wav_tests {
    use super::*;

    fn wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut v = b"RIFF".to_vec();
        v.extend((36 + data.len() as u32).to_le_bytes());
        v.extend(b"WAVEfmt ");
        v.extend(16u32.to_le_bytes());
        v.extend(1u16.to_le_bytes());
        v.extend(channels.to_le_bytes());
        v.extend(rate.to_le_bytes());
        v.extend((rate * channels as u32 * 2).to_le_bytes());
        v.extend((channels * 2).to_le_bytes());
        v.extend(16u16.to_le_bytes());
        v.extend(b"data");
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        v
    }

    #[test]
    fn long_audio_is_cut_in_the_quiet_part() {
        let mut audio = vec![0.5f32; 16_000 * 40];
        let pause = 16_000 * 22;
        audio[pause..pause + 1_600].fill(0.0);
        let parts = split_at_quiet(&audio, 16_000 * 25);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].len(), pause + 800);
        assert_eq!(parts.iter().map(|p| p.len()).sum::<usize>(), audio.len());
        assert_eq!(split_at_quiet(&audio[..10], 16_000).len(), 1);
        assert!(split_at_quiet(&[], 16_000).is_empty());
        assert!(split_at_quiet(&audio, 16_000).iter().all(|p| !p.is_empty() && p.len() <= 16_000));
    }

    #[test]
    fn mono_16k_passes_through_and_stereo_is_averaged() {
        let m = decode_wav_16k_mono(&wav(16_000, 1, &[16384, -16384])).unwrap();
        assert_eq!(m, vec![0.5, -0.5]);
        let s = decode_wav_16k_mono(&wav(16_000, 2, &[16384, 0, -16384, -16384])).unwrap();
        assert_eq!(s, vec![0.25, -0.5]);
    }

    #[test]
    fn resamples_to_16k_and_rejects_garbage() {
        let m = decode_wav_16k_mono(&wav(32_000, 1, &vec![1000; 3200])).unwrap();
        assert_eq!(m.len(), 1600);
        assert!(decode_wav_16k_mono(b"not a wav file at all, definitely not riff data....").is_err());
    }

    #[test]
    fn events_are_bounded_and_drain_in_order() {
        let e = VoiceTaskEvents::default();
        for i in 0..70 {
            e.push("k", serde_json::json!({"i": i}));
        }
        let d = e.drain(100);
        assert_eq!(d.len(), 64);
        assert_eq!(d[0]["details"]["i"], 6);
        assert!(e.drain(10).is_empty());
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    #[test]
    fn shutdown_cancels_and_joins_workers_and_refuses_new_ones() {
        let registry = VoiceTaskRegistry::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let seen = cancel.clone();
        let finished = Arc::new(AtomicBool::new(false));
        let done = finished.clone();
        assert!(registry.spawn("t", cancel, move || {
            while !seen.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            done.store(true, Ordering::SeqCst);
        }));
        assert_eq!(registry.live_tasks(), 1);
        assert!(registry.shutdown(Duration::from_secs(2)));
        assert!(finished.load(Ordering::SeqCst), "worker was joined, not detached");
        assert_eq!(registry.live_tasks(), 0);
        assert!(!registry.spawn("late", Arc::new(AtomicBool::new(false)), || {}));
    }

    #[test]
    fn shutdown_reports_a_worker_that_ignores_cancel_without_hanging() {
        let registry = VoiceTaskRegistry::default();
        let release = Arc::new(AtomicBool::new(false));
        let hold = release.clone();
        assert!(registry.spawn("stuck", Arc::new(AtomicBool::new(false)), move || {
            while !hold.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }));
        let started = Instant::now();
        assert!(!registry.shutdown(Duration::from_millis(100)));
        assert!(started.elapsed() < Duration::from_secs(1));
        release.store(true, Ordering::SeqCst);
    }

    #[test]
    fn a_silent_host_wait_ends_on_cancel() {
        let (_tx, rx) = std::sync::mpsc::channel::<String>();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::SeqCst);
        });
        let started = Instant::now();
        assert_eq!(recv_line(&rx, Duration::from_secs(60), &cancel), Err("cancelled".to_owned()));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn registered_install_is_cancelled_by_shutdown() {
        let dir = std::env::temp_dir().join(format!("aone-inst-{}", std::process::id()));
        let state = InstallState::default();
        let registry = VoiceTaskRegistry::default();
        // An unknown repo fails fast; the point is that the worker is registry-owned and joined.
        assert!(start_registered(&state, "no/such".into(), dir, VoiceTaskEvents::default(), None, &registry));
        assert!(registry.shutdown(Duration::from_secs(5)));
        assert!(!state.running.load(Ordering::SeqCst));
    }
}

#[cfg(test)]
mod slow_server_tests {
    use std::io::{Read, Write};

    #[test]
    fn a_server_that_answers_after_a_second_is_still_downloaded_from() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0u8; 1024]);
            std::thread::sleep(std::time::Duration::from_millis(1200));
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        });
        let body = super::download_agent().get(&url).call().map(|r| r.into_string().unwrap());
        server.join().unwrap();
        assert_eq!(body.ok().as_deref(), Some("ok"));
    }

    #[test]
    fn a_body_that_pauses_is_read_to_the_end() {
        struct Pausing(u8);
        impl Read for Pausing {
            fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
                self.0 += 1;
                if self.0 == 2 {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                }
                if self.0 > 2 {
                    return Ok(0);
                }
                out[0] = self.0;
                Ok(1)
            }
        }
        let mut copied = Vec::new();
        let total = super::copy_with_limits(
            &mut super::SlicedReader::new(Pausing(0)),
            &mut copied,
            &std::sync::atomic::AtomicBool::new(false),
            std::time::Instant::now() + std::time::Duration::from_secs(10),
            std::time::Duration::from_secs(5),
        );
        assert_eq!((total, copied), (Ok(2), vec![1, 2]));
    }
}
