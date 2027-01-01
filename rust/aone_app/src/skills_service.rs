//! Runtime-owned Skills service (KRP-024): the shared library (`skills.rs`) plus durable enablement,
//! registered with the single `Runtime` and exposed through a cloneable, lifecycle-bound handle.
//!
//! Persistence: enablement lives in its own versioned file (atomic replace; a corrupt file is preserved
//! as `.corrupt-N` and treated as empty). The Python app stored it in the `shared_skills` settings
//! bucket, which the Rust Settings schema does not declare yet; on first run the bucket is imported
//! read-only from the legacy settings file, after which the new file is the only source. Moving the
//! bucket into the typed Settings owner is a schema change tracked in the KRP-024 handoff.
//!
//! Every mutation persists BEFORE it is committed in memory: a failed write leaves the previous state.

use crate::skills::{SharedSkillService, SkillError, SkillManifest, SkillSettings, SETTINGS_KEY};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub const ENABLEMENT_FILE: &str = "skills_enablement.json";
const ENABLEMENT_VERSION: u64 = 1;
const MAX_STATE_BYTES: u64 = 1024 * 1024;
const MAX_LEGACY_BYTES: u64 = 16 * 1024 * 1024;
static TMP: AtomicU64 = AtomicU64::new(0);

fn io(e: std::io::Error) -> SkillError {
    SkillError::Io(e.kind().to_string())
}

/// Durable enablement store.
pub struct FileSkillSettingsStore {
    path: PathBuf,
    legacy_settings: Option<PathBuf>,
    legacy_state: Option<PathBuf>,
}

impl FileSkillSettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            legacy_settings: None,
            legacy_state: None,
        }
    }

    /// One-time, read-only import source (the previous Host-owned `skills_state.json`).
    pub fn with_legacy_state_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.legacy_state = Some(path.into());
        self
    }

    /// One-time, read-only import source (the old `settings.json` with a `shared_skills` bucket).
    pub fn with_legacy_settings(mut self, path: impl Into<PathBuf>) -> Self {
        self.legacy_settings = Some(path.into());
        self
    }

    fn preserve_corrupt(&self) {
        for n in 0..100 {
            let mut name = self.path.clone().into_os_string();
            name.push(format!(".corrupt-{n}"));
            let target = PathBuf::from(name);
            if !target.exists() {
                let _ = fs::rename(&self.path, target);
                return;
            }
        }
    }

    /// Returns the stored settings, importing the legacy bucket once, or empty settings.
    pub fn load(&self) -> SkillSettings {
        if let Ok(meta) = fs::symlink_metadata(&self.path) {
            if meta.is_file() && meta.len() <= MAX_STATE_BYTES {
                let parsed = fs::read_to_string(&self.path)
                    .ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .filter(|v| v.get("version").and_then(Value::as_u64).is_some_and(|n| n <= ENABLEMENT_VERSION));
                return match parsed {
                    Some(v) => SkillSettings::from_value(v.get(SETTINGS_KEY)),
                    None => {
                        self.preserve_corrupt();
                        SkillSettings::default()
                    }
                };
            }
            self.preserve_corrupt();
            return SkillSettings::default();
        }
        match self.read_legacy() {
            Some(s) => {
                let _ = self.save(&s); // migration is idempotent: once the file exists the legacy file is never read again
                s
            }
            None => SkillSettings::default(),
        }
    }

    fn read_legacy(&self) -> Option<SkillSettings> {
        // Prefer the old Host-owned file when present; unlike the Settings bucket it already
        // contains the canonical per-character enablement shape. Never delete either source.
        if let Some(path) = &self.legacy_state {
            if let Some(doc) = Self::read_bounded_json(path, MAX_LEGACY_BYTES) {
                return Some(SkillSettings::from_value(Some(&doc)));
            }
        }
        let path = self.legacy_settings.as_ref()?;
        let doc = Self::read_bounded_json(path, MAX_LEGACY_BYTES)?;
        Some(SkillSettings::from_value(doc.get(SETTINGS_KEY)))
    }

    fn read_bounded_json(path: &Path, max_bytes: u64) -> Option<Value> {
        let meta = fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() > max_bytes {
            return None;
        }
        serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
    }

/// Write-then-rename; the previous file stays intact when anything fails.
    pub fn save(&self, settings: &SkillSettings) -> Result<(), SkillError> {
        let doc = json!({"version": ENABLEMENT_VERSION, SETTINGS_KEY: settings.to_value()});
        let mut tmp = self.path.clone().into_os_string();
        tmp.push(format!(".tmp-{}-{}", std::process::id(), TMP.fetch_add(1, Ordering::Relaxed)));
        let tmp = PathBuf::from(tmp);
        let result = (|| {
            if let Some(dir) = self.path.parent() {
                fs::create_dir_all(dir)?;
            }
            let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            std::io::Write::write_all(&mut f, doc.to_string().as_bytes())?;
            f.sync_all()?;
            fs::rename(&tmp, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.map_err(io)
    }
}

struct State {
    service: SharedSkillService,
    settings: SkillSettings,
}

type Shared = Arc<Mutex<Option<State>>>;

fn lock(shared: &Shared) -> MutexGuard<'_, Option<State>> {
    shared.lock().unwrap_or_else(|p| p.into_inner())
}

fn not_ready() -> SkillError {
    SkillError::Io("skills service is not running".into())
}

/// Lifecycle owner: `recover` opens the library, drops install leftovers of a crashed run and loads state.
pub struct SkillsRuntimeService {
    library: PathBuf,
    store: Arc<FileSkillSettingsStore>,
    shared: Shared,
}

/// Cloneable, lifecycle-bound access; every call fails closed while the service is not running.
#[derive(Clone)]
pub struct SkillsHandle {
    shared: Shared,
    store: Arc<FileSkillSettingsStore>,
}

impl SkillsRuntimeService {
    pub fn new(library: impl Into<PathBuf>, store: FileSkillSettingsStore) -> Self {
        Self { library: library.into(), store: Arc::new(store), shared: Arc::new(Mutex::new(None)) }
    }

    pub fn handle(&self) -> SkillsHandle {
        SkillsHandle { shared: Arc::clone(&self.shared), store: Arc::clone(&self.store) }
    }
}

impl crate::Service for SkillsRuntimeService {
    fn name(&self) -> &'static str {
        "skills"
    }

    fn recover(&mut self) -> Result<(), String> {
        if lock(&self.shared).is_some() {
            return Ok(());
        }
        let service = SharedSkillService::new(&self.library).map_err(|e| e.to_string())?;
        // Nothing can be installing while the Runtime is recovering: any staging directory is a crash leftover.
        if let Ok(entries) = fs::read_dir(service.registry.root()) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().starts_with(".skill-install-")
                    && fs::symlink_metadata(entry.path()).is_ok_and(|m| m.is_dir())
                {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
        let settings = self.store.load();
        *lock(&self.shared) = Some(State { service, settings });
        Ok(())
    }

    fn start(&mut self) -> Result<(), String> {
        lock(&self.shared).as_ref().map(|_| ()).ok_or_else(|| "skills recovery did not initialize its owner".to_owned())
    }

    fn stop(&mut self) {
        lock(&self.shared).take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_root(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "aone-skills-store-{label}-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn legacy_host_state_is_migrated_without_deleting_the_source() {
        let root = test_root("legacy-state");
        fs::create_dir_all(&root).unwrap();
        let legacy_path = root.join("skills_state.json");
        let current_path = root.join(ENABLEMENT_FILE);
        fs::write(
            &legacy_path,
            json!({
                "enabled": ["shared-skill"],
                "enabled_by_character": {"kira": ["kira-only"]},
                "disabled_by_character": {"mika": ["shared-skill"]}
            }).to_string(),
        )
        .unwrap();

        let store = FileSkillSettingsStore::new(&current_path)
            .with_legacy_state_file(&legacy_path);
        let migrated = store.load();
        assert_eq!(migrated.enabled, vec!["shared-skill"]);
        assert_eq!(
            migrated.enabled_by_character.get("kira"),
            Some(&vec!["kira-only".to_owned()])
        );
        assert!(legacy_path.exists(), "legacy state must remain as a recovery source");
        let current: Value = serde_json::from_str(&fs::read_to_string(&current_path).unwrap()).unwrap();
        assert_eq!(current["version"], ENABLEMENT_VERSION);
        assert!(current.get(SETTINGS_KEY).is_some());

        let reloaded = FileSkillSettingsStore::new(&current_path).load();
        assert_eq!(reloaded, migrated);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_settings_bucket_is_used_when_no_legacy_host_file_exists() {
        let root = test_root("legacy-settings");
        fs::create_dir_all(&root).unwrap();
        let settings_path = root.join("settings.json");
        let current_path = root.join(ENABLEMENT_FILE);
        fs::write(
            &settings_path,
            json!({
                SETTINGS_KEY: {
                    "enabled": ["from-settings"],
                    "enabled_by_character": {},
                    "disabled_by_character": {}
                }
            }).to_string(),
        )
        .unwrap();
        let store = FileSkillSettingsStore::new(&current_path)
            .with_legacy_settings(&settings_path);
        let migrated = store.load();
        assert_eq!(migrated.enabled, vec!["from-settings"]);
        assert!(settings_path.exists());
        assert!(current_path.exists());
        fs::remove_dir_all(root).unwrap();
    }
}

impl SkillsHandle {
    fn with<T>(&self, f: impl FnOnce(&mut State) -> Result<T, SkillError>) -> Result<T, SkillError> {
        let mut g = lock(&self.shared);
        f(g.as_mut().ok_or_else(not_ready)?)
    }

    pub fn list_installed(&self) -> Result<Vec<SkillManifest>, SkillError> {
        self.with(|s| Ok(s.service.list_installed()))
    }

    /// Install a Skill directory or a bounded `.zip` archive (extraction rules live in `SkillRegistry::install`).
    pub fn install(&self, source: &Path) -> Result<SkillManifest, SkillError> {
        self.with(|s| s.service.install(source))
    }

    /// Removes the Skill and every switch that referenced it; the new state is persisted.
    pub fn uninstall(&self, skill_id: &str) -> Result<bool, SkillError> {
        let store = Arc::clone(&self.store);
        self.with(|s| {
            let mut next = s.settings.clone();
            let removed = s.service.uninstall(skill_id, &mut next)?;
            if removed {
                // the files are already gone; a failed save must not leave stale switches in memory
                s.settings = next.clone();
                store.save(&next)?;
            }
            Ok(removed)
        })
    }

    pub fn set_enabled(&self, skill_id: &str, enabled: bool, character: Option<&str>) -> Result<(), SkillError> {
        let store = Arc::clone(&self.store);
        self.with(|s| {
            let mut next = s.settings.clone();
            s.service.set_enabled(&mut next, skill_id, enabled, character)?;
            store.save(&next)?;
            s.settings = next;
            Ok(())
        })
    }

    pub fn enabled_for(&self, character: &str) -> Result<Vec<String>, SkillError> {
        self.with(|s| Ok(s.service.enabled_for(&s.settings, character)))
    }

    /// Bounded, untrusted guidance for this character ("" when none is enabled).
    pub fn prompt_for(&self, character: &str) -> Result<String, SkillError> {
        self.with(|s| Ok(s.service.prompt_for(&s.settings, character)))
    }

    pub fn settings(&self) -> Result<SkillSettings, SkillError> {
        self.with(|s| Ok(s.settings.clone()))
    }
}
