//! Dictation for the chat box. The microphone is recorded on one worker thread while the local Shenava
//! recognizer loads in its own process; on stop the whole recording is transcribed on this PC. The text only
//! goes into the message field, nothing is spoken back and nothing is sent by itself.
use crate::model_install::VoiceTaskRegistry;
use aone_ipc::envelope::IpcError;
use aone_voice_runtime::{
    mix_to_mono, resample_linear, resampled_frame_count, AudioCaptureRuntime, AudioError, EndpointId,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const RATE: u32 = 16_000;
/// Audio past this point is not kept; the chat box stops the recording at the same length.
const MAX_SECONDS: usize = 180;
/// A recording that is never stopped (window closed, page reloaded) is thrown away.
const ABANDON_AFTER: Duration = Duration::from_secs(MAX_SECONDS as u64 + 60);
const OPEN_TIMEOUT: Duration = Duration::from_secs(10);
/// Stays under the desktop shell's 90 s request limit.
const RESULT_TIMEOUT: Duration = Duration::from_secs(80);
const POLL: Duration = Duration::from_millis(10);

/// An open microphone; dropping it releases the device.
pub trait DictationMic {
    fn sample_rate(&self) -> u32;
    /// Appends the mono samples captured since the last call.
    fn read(&mut self, out: &mut Vec<f32>) -> Result<(), String>;
}

/// Opens the microphone on the worker thread (audio streams cannot move between threads).
pub type OpenMic = Box<dyn FnOnce() -> Result<Box<dyn DictationMic>, IpcError> + Send>;
/// Turns 16 kHz mono audio into text; the flag stops it early.
pub type Recognize = Box<dyn FnOnce(&[f32], &AtomicBool) -> Result<String, String>>;
/// Starts loading the recognizer and returns the function that transcribes once the recording ends.
pub type LoadRecognizer = Box<dyn FnOnce() -> Recognize + Send>;

struct Recording {
    stop: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    released: mpsc::Receiver<()>,
    result: mpsc::Receiver<Result<String, IpcError>>,
}

#[derive(Clone)]
pub struct Dictation {
    tasks: VoiceTaskRegistry,
    current: Arc<Mutex<Option<Recording>>>,
}

fn unavailable() -> IpcError {
    IpcError::new("internal_error", "Dictation could not be started.", true)
}

fn no_speech() -> IpcError {
    IpcError::new("voice.no_speech", "No speech was heard.", true)
}

impl Dictation {
    pub fn new(tasks: VoiceTaskRegistry) -> Self {
        Self { tasks, current: Arc::new(Mutex::new(None)) }
    }

    fn take(&self) -> Option<Recording> {
        self.current.lock().unwrap_or_else(|p| p.into_inner()).take()
    }

    /// Starts recording; a recording that is still running is thrown away first.
    pub fn start(&self, open: OpenMic, gain: f32, load: LoadRecognizer) -> Result<(), IpcError> {
        self.cancel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let (opened_tx, opened) = mpsc::sync_channel(1);
        let (released_tx, released) = mpsc::sync_channel(1);
        let (result_tx, result) = mpsc::sync_channel(1);
        let (stopped, cancelled) = (stop.clone(), cancel.clone());
        let spawned = self.tasks.spawn("aone-dictation", cancel.clone(), move || {
            let mut mic = match open() {
                Ok(mic) => mic,
                Err(error) => {
                    let _ = opened_tx.send(Err(error));
                    return;
                }
            };
            if opened_tx.send(Ok(())).is_err() {
                return;
            }
            let recognize = load();
            let rate = mic.sample_rate();
            let keep = rate as usize * MAX_SECONDS;
            let started = Instant::now();
            let mut audio = Vec::new();
            let mut lost = false;
            while !stopped.load(Ordering::SeqCst) && !cancelled.load(Ordering::SeqCst) && !lost
                && started.elapsed() < ABANDON_AFTER
            {
                std::thread::sleep(POLL);
                lost = mic.read(&mut audio).is_err();
                audio.truncate(keep);
            }
            drop(mic);
            let _ = released_tx.send(());
            // A lost device still transcribes what was heard; an abandoned or cancelled one does not.
            if cancelled.load(Ordering::SeqCst) || (!lost && !stopped.load(Ordering::SeqCst)) {
                return;
            }
            let _ = result_tx.send(transcribe(audio, rate, gain, recognize, &cancelled));
        });
        if !spawned {
            return Err(unavailable());
        }
        match opened.recv_timeout(OPEN_TIMEOUT) {
            Ok(Ok(())) => {}
            Ok(Err(error)) => return Err(error),
            Err(_) => {
                cancel.store(true, Ordering::SeqCst);
                return Err(IpcError::new("voice.mic_unavailable", "The microphone did not respond.", true));
            }
        }
        *self.current.lock().unwrap_or_else(|p| p.into_inner()) =
            Some(Recording { stop, cancel, released, result });
        Ok(())
    }

    /// Ends the recording and returns what was said.
    pub fn stop(&self) -> Result<String, IpcError> {
        let recording = self
            .take()
            .ok_or_else(|| IpcError::new("voice.not_recording", "No recording is running.", false))?;
        recording.stop.store(true, Ordering::SeqCst);
        recording.result.recv_timeout(RESULT_TIMEOUT).unwrap_or_else(|_| {
            recording.cancel.store(true, Ordering::SeqCst);
            Err(IpcError::new("voice.transcription_failed", "Speech recognition did not finish.", true))
        })
    }

    /// Throws the recording away and waits briefly for the microphone to be free again.
    pub fn cancel(&self) -> bool {
        let Some(recording) = self.take() else { return false };
        recording.cancel.store(true, Ordering::SeqCst);
        let _ = recording.released.recv_timeout(Duration::from_secs(1));
        true
    }
}

fn transcribe(
    audio: Vec<f32>,
    rate: u32,
    gain: f32,
    recognize: Recognize,
    cancel: &AtomicBool,
) -> Result<String, IpcError> {
    let mut speech = to_16k(audio, rate);
    if !audible(&speech) {
        return Err(no_speech());
    }
    for sample in &mut speech {
        *sample = (*sample * gain).clamp(-1.0, 1.0);
    }
    let text = recognize(&speech, cancel).map_err(|code| {
        IpcError::new("voice.transcription_failed", &format!("Speech recognition failed ({code})."), true)
    })?;
    match text.trim() {
        "" => Err(no_speech()),
        text => Ok(text.to_owned()),
    }
}

fn to_16k(audio: Vec<f32>, rate: u32) -> Vec<f32> {
    if rate == RATE {
        return audio;
    }
    let mut out = vec![0.0; resampled_frame_count(audio.len(), rate, RATE).unwrap_or(0)];
    let written = resample_linear(&audio, rate, RATE, &mut out).unwrap_or(0);
    out.truncate(written);
    out
}

/// At least 0.3 s long, with some 100 ms above the noise floor of a muted or dead microphone.
fn audible(samples: &[f32]) -> bool {
    samples.len() >= RATE as usize * 3 / 10
        && samples
            .chunks(RATE as usize / 10)
            .any(|window| window.iter().map(|s| s * s).sum::<f32>() / window.len() as f32 > 0.002 * 0.002)
}

struct CpalMic {
    device: AudioCaptureRuntime,
}

impl DictationMic for CpalMic {
    fn sample_rate(&self) -> u32 {
        self.device.input_spec.sample_rate_hz()
    }

    fn read(&mut self, out: &mut Vec<f32>) -> Result<(), String> {
        let channels = self.device.input_spec.channels();
        while let Some(frame) = self.device.capture.try_read() {
            if let Ok(samples) = frame.buffer.f32() {
                let start = out.len();
                out.resize(start + samples.len() / usize::from(channels.max(1)), 0.0);
                if mix_to_mono(samples, channels, &mut out[start..]).is_err() {
                    out.truncate(start);
                }
            }
            let _ = self.device.capture.recycle(frame);
        }
        if self.device.input_failed() {
            return Err("microphone was disconnected".to_owned());
        }
        Ok(())
    }
}

/// The real microphone selected in the voice settings.
pub fn microphone(input: Option<EndpointId>) -> OpenMic {
    Box::new(move || {
        let device = AudioCaptureRuntime::open(input).map_err(|error| match error {
            AudioError::InvalidState(_) => IpcError::new(
                "voice.devices_busy",
                "Stop the live conversation before dictating.",
                false,
            ),
            other => IpcError::new(
                "voice.mic_unavailable",
                &format!("The microphone could not be opened: {other}"),
                true,
            ),
        })?;
        Ok(Box::new(CpalMic { device }) as Box<dyn DictationMic>)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeMic {
        level: f32,
        released: Arc<AtomicBool>,
    }

    impl DictationMic for FakeMic {
        fn sample_rate(&self) -> u32 {
            48_000
        }
        fn read(&mut self, out: &mut Vec<f32>) -> Result<(), String> {
            let level = self.level;
            out.extend((0..48_000).map(|i| if i % 100 < 50 { level } else { -level }));
            Ok(())
        }
    }

    impl Drop for FakeMic {
        fn drop(&mut self) {
            self.released.store(true, Ordering::SeqCst);
        }
    }

    fn fake(level: f32) -> (OpenMic, Arc<AtomicBool>) {
        let released = Arc::new(AtomicBool::new(false));
        let flag = released.clone();
        let open: OpenMic = Box::new(move || Ok(Box::new(FakeMic { level, released: flag }) as Box<dyn DictationMic>));
        (open, released)
    }

    fn says(text: &'static str) -> LoadRecognizer {
        Box::new(move || {
            Box::new(move |speech: &[f32], _: &AtomicBool| {
                // Whole seconds at 48 kHz arrive here as whole seconds at 16 kHz.
                assert_eq!(speech.len() % 16_000, 0);
                Ok(text.to_owned())
            })
        })
    }

    fn pause() {
        std::thread::sleep(Duration::from_millis(40));
    }

    #[test]
    fn a_recording_becomes_text_and_frees_the_microphone() {
        let dictation = Dictation::new(VoiceTaskRegistry::default());
        let (open, released) = fake(0.3);
        dictation.start(open, 1.0, says("  سلام کیرا ")).unwrap();
        pause();
        assert_eq!(dictation.stop().unwrap(), "سلام کیرا");
        assert!(released.load(Ordering::SeqCst));
        assert_eq!(dictation.stop().unwrap_err().code, "voice.not_recording");
    }

    #[test]
    fn silence_never_reaches_the_recognizer() {
        let dictation = Dictation::new(VoiceTaskRegistry::default());
        let (open, _) = fake(0.0);
        dictation.start(open, 1.0, Box::new(|| Box::new(|_: &[f32], _: &AtomicBool| panic!("silence")))).unwrap();
        pause();
        assert_eq!(dictation.stop().unwrap_err().code, "voice.no_speech");
    }

    #[test]
    fn cancel_releases_the_microphone_and_open_errors_are_passed_on() {
        let dictation = Dictation::new(VoiceTaskRegistry::default());
        let (open, released) = fake(0.3);
        dictation.start(open, 1.0, says("x")).unwrap();
        assert!(dictation.cancel());
        assert!(released.load(Ordering::SeqCst));
        assert!(!dictation.cancel());
        let failing: OpenMic = Box::new(|| Err(IpcError::new("voice.mic_unavailable", "no mic", true)));
        assert_eq!(dictation.start(failing, 1.0, says("x")).unwrap_err().code, "voice.mic_unavailable");
    }
}
