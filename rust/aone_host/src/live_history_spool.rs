//! Live transcript turns are written to disk before they are queued, so a crash or power cut
//! before the SQLite commit cannot lose them (BUG-014).

use serde_json::{json, Value};
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct LiveHistoryTurn {
    pub turn_id: String,
    pub role: String,
    pub text: String,
    /// The spool file to delete once the turn is committed.
    pub spooled: Option<PathBuf>,
}

pub(crate) struct LiveHistorySpool {
    dir: PathBuf,
    next: AtomicU64,
}

impl LiveHistorySpool {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            next: AtomicU64::new(0),
        }
    }

    pub(crate) fn save(&self, turn: &LiveHistoryTurn) -> std::io::Result<PathBuf> {
        fs::create_dir_all(&self.dir)?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis());
        let order = self.next.fetch_add(1, Ordering::Relaxed);
        let name = format!("{millis:016}-{order:06}");
        let staged = self.dir.join(format!("{name}.tmp"));
        let path = self.dir.join(format!("{name}.json"));
        let body = json!({"turn_id": turn.turn_id, "role": turn.role, "text": turn.text});
        let mut file = fs::File::create(&staged)?;
        file.write_all(body.to_string().as_bytes())?;
        file.sync_data()?;
        drop(file);
        fs::rename(&staged, &path)?;
        Ok(path)
    }

    /// Turns that an earlier run queued but never committed, oldest first.
    pub(crate) fn pending(&self) -> Vec<LiveHistoryTurn> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
            .collect();
        paths.sort();
        paths.into_iter().filter_map(read_turn).collect()
    }
}

fn read_turn(path: PathBuf) -> Option<LiveHistoryTurn> {
    let value: Value = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
    let field = |name: &str| value[name].as_str().map(str::to_owned);
    Some(LiveHistoryTurn {
        turn_id: field("turn_id")?,
        role: field("role")?,
        text: field("text")?,
        spooled: Some(path),
    })
}
