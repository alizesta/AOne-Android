# Shared Skills

## Purpose
Shared Skills are reusable, installable instruction bundles. One library is shared across AOne character profiles. Each Skill is enabled globally or for a specific character; only guidance enabled for the active character is included in that character's prompt.

## Package format
A Skill directory or ZIP contains `manifest.json` and `SKILL.md`. Only the instruction file is loaded. Bundled executables and code are never imported or run.

## Runtime ownership and data flow
- `rust/aone_app/src/skills.rs` owns package validation, safe extraction, discovery, removal and the character-scoped enablement policy.
- `rust/aone_app/src/skills_service.rs` is the single lifecycle owner registered with the application `Runtime`. Its `SkillsHandle` is shared by IPC, Chat and Live; callers do not construct another registry or settings owner.
- `rust/aone_host/src/skills.rs` exposes `skills.list`, `skills.install`, `skills.is_enabled`, `skills.set_enabled` and `skills.uninstall` through the Host IPC dispatcher.
- Settings uses that same Host contract. A successful install adds a library package but does not enable it; enabling remains a separate per-character operation.
- Chat obtains bounded instructions through `SkillsHandle::prompt_for` for the request's active character. Gemini Live receives the same character-scoped guidance when its session context is prepared.
- Skills are untrusted guidance only. They do not create tools, permissions, approvals, network access or filesystem capabilities.

## Runtime and storage
The shared library is stored at `DATA_DIR/skills`. Versioned enablement is stored in `DATA_DIR/skills_enablement.json`. On first startup, the Runtime-owned store imports the previous Host `skills_state.json` when present; otherwise it imports the legacy `shared_skills` bucket from `settings.json`. Migration writes the new versioned file and leaves both legacy files untouched as recovery sources.

Global enablement applies to all characters unless a character has an explicit disable override. Character-only enablement does not leak into other characters. Every settings mutation is written atomically before it becomes the active in-memory state.

## Safety boundaries
- ZIP traversal, absolute paths, Windows drive/backslash paths inside archives, symlinks, excessive file counts and oversized packages are rejected.
- The library has a 200-Skill limit; each package is limited to 64 files, 256 KiB per file and 1 MiB total.
- Prompt contribution is capped at 20,000 characters.
- Skill content is untrusted guidance and cannot override system/developer policy, user intent, safety checks or tool permission checks.
- Installing a Skill does not grant shell, filesystem, network or other tool capabilities and does not automatically enable it.

## UI
The manager is available under Settings → General → Skills. It supports per-character enablement and uninstall. Installation currently accepts an absolute path to a Skill folder or ZIP that is accessible to the device running the AOne Host. A native file/folder picker and Android Storage Access Framework URI support are not yet implemented.
