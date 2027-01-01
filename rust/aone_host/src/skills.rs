//! `skills.*` IPC over the Runtime-owned Skills lifecycle and persistence service.
use aone_app::skills::SkillError;
use aone_app::skills_service::SkillsHandle;
use aone_ipc::dispatch::Dispatcher;
use aone_ipc::envelope::{CommandRequest, IpcError};
use serde_json::{json, Value};
use std::path::PathBuf;

fn map(e: SkillError) -> IpcError {
    match e {
        SkillError::Invalid(m) => IpcError::new("invalid_payload", &m, false),
        SkillError::NotFound(_) => IpcError::new("not_found", "skill not found", false),
        SkillError::Io(_) => IpcError::new("internal_error", "skill storage error", true),
    }
}

fn s<'a>(r: &'a CommandRequest, k: &str) -> &'a str {
    r.payload.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn character(r: &CommandRequest) -> String {
    r.payload
        .get("character_id")
        .and_then(Value::as_str)
        .or(r.character_id.as_deref())
        .unwrap_or("kira")
        .to_owned()
}

pub fn register(d: &mut Dispatcher, skills: SkillsHandle) -> Result<(), String> {
    let list = skills.clone();
    d.register(
        "skills.list",
        Box::new(move |_| {
            let items = list.list_installed().map_err(map)?;
            let settings = list.settings().map_err(map)?;
            let skills: Vec<Value> = items
                .into_iter()
                .map(|m| {
                    let enabled = settings.enabled.contains(&m.skill_id);
                    json!({
                        "skill_id": m.skill_id,
                        "name": m.name,
                        "version": m.version,
                        "description": m.description,
                        "enabled": enabled
                    })
                })
                .collect();
            Ok(json!({"skills": skills}))
        }),
    )?;

    let enabled = skills.clone();
    d.register(
        "skills.is_enabled",
        Box::new(move |r| {
            let character = character(r);
            let id = s(r, "skill_id").trim().to_lowercase();
            if id.is_empty() {
                return Err(IpcError::new("invalid_payload", "skill_id is required", false));
            }
            let on = enabled
                .enabled_for(&character)
                .map_err(map)?
                .iter()
                .any(|item| item == &id);
            Ok(json!({"enabled": on}))
        }),
    )?;

    let set = skills.clone();
    d.register(
        "skills.set_enabled",
        Box::new(move |r| {
            let id = s(r, "skill_id");
            let value = r
                .payload
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or_else(|| IpcError::new("invalid_payload", "enabled must be a boolean", false))?;
            let character = character(r);
            set.set_enabled(id, value, Some(&character)).map_err(map)?;
            Ok(json!({"enabled": value}))
        }),
    )?;

    let uninstall = skills.clone();
    d.register(
        "skills.uninstall",
        Box::new(move |r| {
            let removed = uninstall.uninstall(s(r, "skill_id")).map_err(map)?;
            Ok(json!({"removed": removed}))
        }),
    )?;

    d.register(
        "skills.install",
        Box::new(move |r| {
            let source = PathBuf::from(s(r, "source_path").trim());
            if !source.is_absolute() {
                return Err(IpcError::new(
                    "invalid_payload",
                    "source_path must be an absolute path to a Skill folder or ZIP",
                    false,
                ));
            }
            let manifest = skills.install(&source).map_err(map)?;
            Ok(json!({
                "installed": true,
                "skill_id": manifest.skill_id,
                "name": manifest.name,
                "version": manifest.version,
                "description": manifest.description
            }))
        }),
    )
}
