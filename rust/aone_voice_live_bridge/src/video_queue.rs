//! The one-slot video path between screen capture and the Gemini Live socket writer.
//!
//! Only the newest frame matters for live vision, so a frame still waiting when the next one
//! arrives is replaced. "Written" means the WebSocket accepted the whole message: Gemini sends no
//! receipt for video, so no counter here proves that the model saw a frame.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const MAX_VIDEO_BYTES: usize = 4 * 1024 * 1024;

pub(crate) fn video_mime_type(image: &[u8]) -> Option<&'static str> {
    if image.len() < 8 || image.len() > MAX_VIDEO_BYTES {
        return None;
    }
    if image.starts_with(&[0xff, 0xd8]) && image.ends_with(&[0xff, 0xd9]) {
        Some("image/jpeg")
    } else if image.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])
        && image.ends_with(&[b'I', b'E', b'N', b'D', 0xae, b'B', 0x60, 0x82])
    {
        Some("image/png")
    } else {
        None
    }
}

pub(crate) struct VideoFrame {
    pub(crate) mime_type: &'static str,
    pub(crate) bytes: Vec<u8>,
}

/// Gives every queue of this process its own identity.
static NEXT_TRANSPORT: AtomicU64 = AtomicU64::new(1);

/// Delivery counters of one Live transport, cumulative across its reconnects.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VideoStats {
    /// Which transport counted; counters of different transports do not compare.
    pub transport: u64,
    /// Which socket is running: 0 before the first one, then one more per (re)connection.
    pub session: u64,
    /// Frames accepted into the send queue.
    pub queued: u64,
    /// Frames the WebSocket accepted.
    pub written: u64,
    /// Frames overwritten by a newer one before they were sent.
    pub replaced: u64,
    /// Frames whose WebSocket send failed or timed out.
    pub failed: u64,
    /// When the running socket last accepted a frame; `None` after a reconnect until it does.
    pub last_written_unix_ms: Option<u64>,
}

#[derive(Default)]
struct State {
    slot: Option<VideoFrame>,
    stats: VideoStats,
}

pub(crate) struct VideoQueue(Mutex<State>);

impl Default for VideoQueue {
    fn default() -> Self {
        let mut state = State::default();
        state.stats.transport = NEXT_TRANSPORT.fetch_add(1, Ordering::Relaxed);
        Self(Mutex::new(state))
    }
}

impl VideoQueue {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Accepts a JPEG or PNG frame; anything else is refused.
    pub(crate) fn queue(&self, image: &[u8]) -> bool {
        let Some(mime_type) = video_mime_type(image) else {
            return false;
        };
        let frame = VideoFrame {
            mime_type,
            bytes: image.to_vec(),
        };
        let mut state = self.state();
        if state.slot.replace(frame).is_some() {
            state.stats.replaced += 1;
        }
        state.stats.queued += 1;
        true
    }

    pub(crate) fn take(&self) -> Option<VideoFrame> {
        self.state().slot.take()
    }

    /// Drops the waiting frame when capture stops; that is intended, so it is not counted.
    pub(crate) fn clear(&self) {
        self.state().slot = None;
    }

    pub(crate) fn connected(&self) {
        let mut state = self.state();
        state.stats.session += 1;
        state.stats.last_written_unix_ms = None;
    }

    pub(crate) fn written(&self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or_default();
        let mut state = self.state();
        state.stats.written += 1;
        state.stats.last_written_unix_ms = Some(now);
    }

    pub(crate) fn failed(&self) {
        self.state().stats.failed += 1;
    }

    pub(crate) fn stats(&self) -> VideoStats {
        self.state().stats
    }
}

#[cfg(test)]
mod tests {
    use super::{video_mime_type, VideoQueue, MAX_VIDEO_BYTES};

    const JPEG: [u8; 8] = [0xff, 0xd8, 1, 2, 3, 4, 0xff, 0xd9];

    #[test]
    fn counts_replaced_written_and_failed_frames_apart() {
        let queue = VideoQueue::default();
        assert!(!queue.queue(b"not-an-image"));
        assert_ne!(queue.stats().transport, VideoQueue::default().stats().transport);
        queue.connected();
        assert!(queue.queue(&JPEG));
        assert!(queue.queue(&JPEG));
        assert!(queue.take().is_some());
        queue.written();
        assert!(queue.queue(&JPEG));
        assert!(queue.take().is_some());
        queue.failed();
        let stats = queue.stats();
        let counted = (
            stats.session,
            stats.queued,
            stats.replaced,
            stats.written,
            stats.failed,
        );
        assert_eq!(counted, (1, 3, 1, 1, 1));
        assert!(stats.last_written_unix_ms.is_some());
    }

    #[test]
    fn a_new_socket_has_no_written_frame_and_cleared_frames_are_not_counted() {
        let queue = VideoQueue::default();
        queue.connected();
        assert!(queue.queue(&JPEG));
        assert!(queue.take().is_some());
        queue.written();
        assert!(queue.queue(&JPEG));
        queue.clear();
        queue.connected();
        let stats = queue.stats();
        assert_eq!((stats.session, stats.written, stats.replaced), (2, 1, 0));
        assert_eq!(stats.last_written_unix_ms, None);
    }

    #[test]
    fn validates_jpeg_and_native_png_frames_and_returns_the_exact_mime_type() {
        let mut jpeg = JPEG.to_vec();
        assert_eq!(video_mime_type(&jpeg), Some("image/jpeg"));

        let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        png.extend_from_slice(&[b'I', b'E', b'N', b'D', 0xae, b'B', 0x60, 0x82]);
        assert_eq!(video_mime_type(&png), Some("image/png"));

        jpeg.pop();
        assert_eq!(video_mime_type(&jpeg), None);
        png.pop();
        assert_eq!(video_mime_type(&png), None);
    }

    #[test]
    fn rejects_empty_unknown_and_oversized_video_payloads() {
        assert_eq!(video_mime_type(&[]), None);
        assert_eq!(video_mime_type(b"not-an-image"), None);
        let mut oversized = vec![0u8; MAX_VIDEO_BYTES + 1];
        oversized[..2].copy_from_slice(&[0xff, 0xd8]);
        let len = oversized.len();
        oversized[len - 2..].copy_from_slice(&[0xff, 0xd9]);
        assert_eq!(video_mime_type(&oversized), None);
    }
}
