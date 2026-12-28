//! Lets the chat and Live models store what the user says about themselves. The pattern-based
//! extractor only catches a few exact phrasings, so without this a name said any other way was
//! never remembered in another conversation.
use crate::chat_tools::{Approver, ToolContext, ToolFactory};
use aone_app::memory_emotion::MemoryHandle;
use aone_chat::gateway::{ToolCall, ToolSpec};
use aone_chat::tools::{ToolPort, ToolResult};
use aone_emotional_engine::CharacterId;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const TOOL: &str = "aone_remember";
/// A game note is stored as "🎮 <game> | <note>", so it is readable and editable on the Memories page.
const GAME_MARK: &str = "🎮 ";
const NOTE_CHARS: usize = 200;
const SHOWN_GAME_NOTES: usize = 5;

/// Lower-case words only, padded, so names compare without ™, punctuation or extra spaces.
fn words(text: &str) -> String {
    let spaced: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    format!(" {} ", spaced.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase())
}

fn same_game(window: &str, game: &str) -> bool {
    let (window, game) = (words(window), words(game));
    // A short game name or window title would match almost anything.
    game.len() >= 5 && (window.contains(&game) || (window.len() >= 10 && game.contains(&window)))
}

/// The newest notes kept for the game shown in `window`, on one line; empty when there are none.
pub(crate) fn game_notes(memory: &MemoryHandle, window: &str) -> String {
    let Ok(character) = CharacterId::new("kira") else {
        return String::new();
    };
    let Ok(mut items) = memory.list_items(&character, false, 512) else {
        return String::new();
    };
    items.sort_by(|a, b| b.ts.cmp(&a.ts));
    items
        .iter()
        .filter(|item| item.kind == "note")
        .filter_map(|item| item.text.split_once(GAME_MARK)?.1.split_once(" | "))
        .filter(|(game, _)| same_game(window, game))
        .map(|(_, note)| note)
        .take(SHOWN_GAME_NOTES)
        .collect::<Vec<_>>()
        .join("; ")
}

pub struct MemoryTools {
    memory: MemoryHandle,
}

impl MemoryTools {
    pub fn new(memory: MemoryHandle) -> Self {
        Self { memory }
    }
}

impl ToolFactory for MemoryTools {
    fn open(&self, ctx: ToolContext, _approve: Approver) -> Option<Box<dyn ToolPort>> {
        // AOne only, like the other chat tools: a route without tool support rejects any tool turn.
        if ctx.character != "kira" {
            return None;
        }
        Some(Box::new(MemoryPort {
            memory: self.memory.clone(),
            character: CharacterId::new(&ctx.character).ok()?,
        }))
    }

    fn system_guidance(&self, ctx: &ToolContext) -> Option<String> {
        if ctx.character != "kira" {
            return None;
        }
        Some(
            "LONG-TERM MEMORY: when the user tells you something lasting about themselves (their \
             name, what to call them, age, job, home, likes, plans) or asks you to remember \
             something, call aone_remember so it survives into other conversations. For a note \
             about a game being played, also pass its name as game. Never say you \
             will remember it unless that call succeeded. Do not store passwords, keys or \
             account numbers."
                .to_owned(),
        )
    }
}

struct MemoryPort {
    memory: MemoryHandle,
    character: CharacterId,
}

impl MemoryPort {
    fn store(&self, kind: &str, value: &str, game: Option<&str>) -> Result<(), String> {
        if let Some(game) = game.filter(|game| !game.is_empty()) {
            if kind != "note" {
                return Err("game goes with kind note".to_owned());
            }
            let game = game.replace('|', " ");
            let tagged: String = format!("{GAME_MARK}{game} | {value}").chars().take(NOTE_CHARS).collect();
            return self
                .memory
                .add_note(&self.character, &tagged, None)
                .map(|_| ())
                .map_err(|error| error.to_string());
        }
        // Name and nickname go through the extractor so they become pinned identity facts that
        // supersede older ones; everything else is kept as a note.
        // The extractor reads one token, so keep compound names ("علی رضا") whole.
        let token = value.split_whitespace().collect::<Vec<_>>().join("\u{200c}");
        let sentence = match kind {
            "name" => format!("اسم من {token} است"),
            "nickname" => format!("صدام کن {token}"),
            "note" => {
                return self
                    .memory
                    .add_note(&self.character, value, None)
                    .map(|_| ())
                    .map_err(|error| error.to_string());
            }
            _ => return Err("kind must be name, nickname or note".to_owned()),
        };
        let wanted = if kind == "name" { "name" } else { "nick" };
        let extracted = kira_memory_engine::extract::extract_facts_detailed(&sentence)
            .map_err(|error| error.to_string())?;
        if !extracted.iter().any(|fact| fact.kind == wanted) {
            return Err("that does not look like a name".to_owned());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "the clock is invalid".to_owned())?;
        let flags = crate::memory_observer::flags(stamp.as_secs() as i64)?;
        self.memory
            .enqueue_observation(
                &self.character,
                &format!("remember-{}", stamp.as_nanos()),
                "user",
                &sentence,
                stamp.as_secs() as i64,
                &flags,
            )
            // Queued only, never waited on: this may run on the chat or Live turn thread, and the
            // next turn's memory block drains the worker before reading.
            .map_err(|error| error.to_string())
    }
}

impl ToolPort for MemoryPort {
    fn specs(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: TOOL.to_owned(),
            description: "Store a lasting fact about the user in long-term memory, shared by all \
                          conversations."
                .to_owned(),
            schema: json!({
                "type": "object",
                "properties": {
                    "kind": {"type": "string", "enum": ["name", "nickname", "note"]},
                    "value": {"type": "string", "minLength": 1, "maxLength": 200,
                        "description": "For name/nickname only the name itself; for note one short sentence."},
                    "game": {"type": "string", "maxLength": 60,
                        "description": "Only for a note about a game being played (where the user is stuck, their goal, progress): the game's name as in the window title. The note comes back when that game is open again."}
                },
                "required": ["kind", "value"],
                "additionalProperties": false
            }),
        }]
    }

    fn execute(&self, call: &ToolCall, cancel: &AtomicBool) -> ToolResult {
        let fail = |text: String| ToolResult { text, is_error: true };
        if cancel.load(Ordering::Acquire) {
            return fail("cancelled".to_owned());
        }
        if call.name != TOOL {
            return fail("unknown memory tool".to_owned());
        }
        let text = |key: &str| call.arguments.get(key).and_then(|v| v.as_str()).map(str::trim);
        let (Some(kind), Some(value)) = (text("kind"), text("value")) else {
            return fail("kind and value are required".to_owned());
        };
        match self.store(kind, value, text("game")) {
            Ok(()) => ToolResult { text: "Stored in long-term memory.".to_owned(), is_error: false },
            Err(error) => fail(format!("Not stored: {error}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remembered_name_is_in_the_next_conversations_memory_block() {
        use aone_app::memory_emotion::MemoryEmotionServices;
        let directory = tempfile::tempdir().unwrap();
        let emotion = directory.path().join("emotion");
        let profile = aone_emotional_engine::CharacterProfile {
            id: CharacterId::new("kira").unwrap(),
            display_name: "AOne".to_owned(),
            identity_version: 1,
            baseline_traits: std::collections::BTreeMap::new(),
        };
        let services = MemoryEmotionServices::new(
            std::sync::Arc::new(
                crate::emotion_sqlite_store::EmotionSqliteCheckpointStore::new(emotion.clone()),
            ),
            emotion,
            directory.path().join("memory"),
            vec![profile],
            std::sync::Arc::new(aone_core::kernel::SystemClock),
        )
        .unwrap();
        let (builder, _emotion, memory) = services.register_into(aone_app::RuntimeBuilder::new());
        let mut runtime = builder.build().unwrap();
        runtime.start().unwrap();
        let port = MemoryPort { memory: memory.clone(), character: CharacterId::new("kira").unwrap() };
        port.store("name", "زستا", None).unwrap();
        port.store("note", "stuck at the Margit boss", Some("Elden Ring")).unwrap();
        port.store("note", "stuck at the Margit boss", Some("Elden Ring")).unwrap();
        port.store("note", "wants every gwent card", Some("The Witcher 3: Wild Hunt")).unwrap();
        assert_eq!(game_notes(&memory, "ELDEN RING™"), "stuck at the Margit boss");
        assert_eq!(game_notes(&memory, "The Witcher 3"), "wants every gwent card");
        assert_eq!(game_notes(&memory, "Google Chrome"), "");
        assert_eq!(game_notes(&memory, ""), "");
        memory.flush_observations().unwrap();
        let block = memory
            .build_context(&port.character, &[], false, Some("اسمم چیه؟"), 4_000)
            .unwrap();
        assert!(block.contains("زستا"), "{block}");
    }
}
