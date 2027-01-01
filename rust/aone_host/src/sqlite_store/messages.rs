//! Message and turn persistence: append, rewind/replace transactions, recent history.
#[allow(unused_imports)]
use super::*;

impl SqliteChatStore {
    pub(super) fn insert(
        &self,
        character: &str,
        conversation: &str,
        role: &str,
        text: &str,
        turn: Option<&str>,
    ) -> Result<u64, String> {
        if !["user", "assistant", "system"].contains(&role) {
            return Err("invalid role".into());
        }
        self.create_conversation(character, conversation, "", &json!({}))?;
        let mut con = self.con();
        // One commit (one disk sync) per message, and never half a message.
        let tx = con.transaction().map_err(e)?;
        if let Some(turn_id) = turn {
            // Replayed Live delivery returns the committed row instead of creating a duplicate.
            // Role is part of the key because user and assistant messages share one turn ID.
            let existing: Option<i64> = tx
                .query_row(
                    "SELECT id FROM messages
                     WHERE character_id=? AND conversation_id=? AND role=?
                       AND json_valid(metadata)
                       AND json_extract(metadata,'$.turn_id')=?
                     ORDER BY id ASC LIMIT 1",
                    params![character, conversation, role, turn_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(e)?;
            if let Some(id) = existing {
                tx.commit().map_err(e)?;
                return Ok(id as u64);
            }
        }
        tx.execute(
            "INSERT INTO messages(role, content, created_at, character_id, conversation_id, metadata, status) VALUES (?, ?, datetime('now'), ?, ?, ?, 'complete')",
            params![
                role,
                text,
                character,
                conversation,
                turn.map_or_else(|| "{}".to_owned(), |t| json!({"turn_id": t}).to_string())
            ],
        )
        .map_err(e)?;
        tx.execute(
            "UPDATE conversations SET updated_at=datetime('now') WHERE id=?",
            [conversation],
        )
        .map_err(e)?;
        let id = tx.last_insert_rowid() as u64;
        if role == "user" {
            refresh_auto_title(&tx, character, conversation)?;
        }
        tx.commit().map_err(e)?;
        Ok(id)
    }


}

impl ChatStore for SqliteChatStore {
    fn append(
        &self,
        character: &str,
        conversation: &str,
        role: &str,
        text: &str,
    ) -> Result<u64, String> {
        aone_app::telemetry_runtime::measure_result("chat_store", "append", None, Vec::new(), || {
            self.insert(character, conversation, role, text, None)
        })
    }

    fn append_turn(
        &self,
        character: &str,
        conversation: &str,
        role: &str,
        text: &str,
        turn: &str,
    ) -> Result<u64, String> {
        aone_app::telemetry_runtime::measure_result("chat_store", "append_turn", None, Vec::new(), || {
            self.insert(character, conversation, role, text, Some(turn))
        })
    }

    fn rewind_turn(
        &self,
        character: &str,
        conversation: &str,
        turn: &str,
    ) -> Result<Option<String>, String> {
        let (original, _) = self.rewind_turn_with_deleted_ids(character, conversation, turn)?;
        Ok(original)
    }

    fn rewind_turn_with_deleted_ids(
        &self,
        character: &str,
        conversation: &str,
        turn: &str,
    ) -> Result<(Option<String>, Vec<u64>), String> {
        let mut con = self.con();
        let tx = con.transaction().map_err(e)?;
        let owner: Option<String> = tx
            .query_row(
                "SELECT character_id FROM conversations WHERE id=?",
                [conversation],
                |row| row.get(0),
            )
            .optional()
            .map_err(e)?;
        if owner.as_deref() != Some(character) {
            return Err("unknown conversation".into());
        }
        let first: Option<i64> = tx
            .query_row(
                "SELECT MIN(id) FROM messages WHERE character_id=? AND conversation_id=? AND json_valid(metadata) AND json_extract(metadata,'$.turn_id')=?",
                params![character, conversation, turn],
                |row| row.get(0),
            )
            .map_err(e)?;
        let Some(first) = first else {
            return Err("unknown turn".into());
        };
        let original: Option<String> = tx
            .query_row(
                "SELECT content FROM messages WHERE character_id=? AND conversation_id=? AND role='user' AND json_valid(metadata) AND json_extract(metadata,'$.turn_id')=? ORDER BY id ASC LIMIT 1",
                params![character, conversation, turn],
                |row| row.get(0),
            )
            .optional()
            .map_err(e)?;
        let deleted_ids = {
            let mut statement = tx
                .prepare("SELECT id FROM messages WHERE character_id=? AND conversation_id=? AND id>=? ORDER BY id")
                .map_err(e)?;
            let rows = statement
                .query_map(params![character, conversation, first], |row| row.get::<_, i64>(0))
                .map_err(e)?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(e)?
                .into_iter()
                .map(|id| u64::try_from(id).map_err(|_| "invalid chat message ID".to_owned()))
                .collect::<Result<Vec<_>, _>>()?
        };
        let deleted_count = tx
            .execute(
                "DELETE FROM messages WHERE character_id=? AND conversation_id=? AND id>=?",
                params![character, conversation, first],
            )
            .map_err(e)?;
        if deleted_count != deleted_ids.len() {
            return Err("chat rewind deleted-message count changed inside transaction".into());
        }
        tx.commit().map_err(e)?;
        Ok((original, deleted_ids))
    }

    fn rewind_message_ids(
        &self,
        character: &str,
        conversation: &str,
        turn: &str,
    ) -> Result<Vec<u64>, String> {
        if !self.owns(character, conversation)? {
            return Err("unknown conversation".into());
        }
        let con = self.con();
        let first: Option<i64> = con
            .query_row(
                "SELECT MIN(id) FROM messages WHERE character_id=? AND conversation_id=? AND json_valid(metadata) AND json_extract(metadata,'$.turn_id')=?",
                params![character, conversation, turn],
                |r| r.get(0),
            )
            .map_err(e)?;
        let Some(first) = first else {
            return Err("unknown turn".into());
        };
        let mut statement = con
            .prepare("SELECT id FROM messages WHERE character_id=? AND conversation_id=? AND id>=? ORDER BY id")
            .map_err(e)?;
        let ids = statement
            .query_map(params![character, conversation, first], |r| r.get::<_, i64>(0))
            .map_err(e)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(e)?;
        Ok(ids.into_iter().filter_map(|id| u64::try_from(id).ok()).collect())
    }

    fn replace_turn(
        &self,
        character: &str,
        conversation: &str,
        turn: &str,
        new_text: &str,
        new_turn_id: &str,
        allow_empty: bool,
    ) -> Result<(String, u64), String> {
        let (replacement, id, _) = self.replace_turn_with_deleted_ids(
            character,
            conversation,
            turn,
            new_text,
            new_turn_id,
            allow_empty,
        )?;
        Ok((replacement, id))
    }

    fn replace_turn_with_deleted_ids(
        &self,
        character: &str,
        conversation: &str,
        turn: &str,
        new_text: &str,
        new_turn_id: &str,
        allow_empty: bool,
    ) -> Result<(String, u64, Vec<u64>), String> {
        // Rewind, exact deleted-ID capture and replacement append share one transaction.
        let mut con = self.con();
        let tx = con.transaction().map_err(e)?;
        let owner: Option<String> = tx
            .query_row(
                "SELECT character_id FROM conversations WHERE id=?",
                [conversation],
                |row| row.get(0),
            )
            .optional()
            .map_err(e)?;
        if owner.as_deref() != Some(character) {
            return Err("unknown conversation".into());
        }
        let first: Option<i64> = tx
            .query_row(
                "SELECT MIN(id) FROM messages WHERE character_id=? AND conversation_id=? AND json_valid(metadata) AND json_extract(metadata,'$.turn_id')=?",
                params![character, conversation, turn],
                |row| row.get(0),
            )
            .map_err(e)?;
        let Some(first) = first else {
            return Err("unknown turn".into());
        };
        let original: Option<String> = tx
            .query_row(
                "SELECT content FROM messages WHERE character_id=? AND conversation_id=? AND role='user' AND json_valid(metadata) AND json_extract(metadata,'$.turn_id')=? ORDER BY id ASC LIMIT 1",
                params![character, conversation, turn],
                |row| row.get(0),
            )
            .optional()
            .map_err(e)?;
        let replacement = if new_text.trim().is_empty() {
            original.unwrap_or_default()
        } else {
            new_text.to_owned()
        };
        if replacement.trim().is_empty() && !allow_empty {
            return Err("unknown turn".into());
        }
        let deleted_ids = {
            let mut statement = tx
                .prepare("SELECT id FROM messages WHERE character_id=? AND conversation_id=? AND id>=? ORDER BY id")
                .map_err(e)?;
            let rows = statement
                .query_map(params![character, conversation, first], |row| row.get::<_, i64>(0))
                .map_err(e)?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(e)?
                .into_iter()
                .map(|id| u64::try_from(id).map_err(|_| "invalid chat message ID".to_owned()))
                .collect::<Result<Vec<_>, _>>()?
        };
        let deleted_count = tx
            .execute(
                "DELETE FROM messages WHERE character_id=? AND conversation_id=? AND id>=?",
                params![character, conversation, first],
            )
            .map_err(e)?;
        if deleted_count != deleted_ids.len() {
            return Err("chat replace deleted-message count changed inside transaction".into());
        }
        tx.execute(
            "INSERT INTO messages(role, content, created_at, character_id, conversation_id, metadata, status) VALUES ('user', ?, datetime('now'), ?, ?, ?, 'complete')",
            params![replacement, character, conversation, json!({"turn_id": new_turn_id}).to_string()],
        )
        .map_err(e)?;
        let id = u64::try_from(tx.last_insert_rowid()).map_err(|_| "invalid replacement message ID".to_owned())?;
        tx.execute(
            "UPDATE conversations SET updated_at=datetime('now') WHERE id=? AND character_id=?",
            params![conversation, character],
        )
        .map_err(e)?;
        tx.commit().map_err(e)?;
        Ok((replacement, id, deleted_ids))
    }

    fn summary_chunk(
        &self,
        character: &str,
        after_id: u64,
        keep: usize,
        chunk: usize,
    ) -> Result<Vec<(u64, String, String)>, String> {
        let needed = keep.saturating_add(chunk);
        let con = self.con();
        let mut statement = con
            .prepare(
                "SELECT id, role, content FROM messages WHERE character_id=? AND id>? AND status='complete'
                 AND role IN ('user','assistant') ORDER BY id LIMIT ?",
            )
            .map_err(e)?;
        let mut rows = statement
            .query_map(params![character, after_id as i64, needed as i64], |row| {
                Ok((row.get::<_, i64>(0)? as u64, row.get(1)?, row.get(2)?))
            })
            .map_err(e)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(e)?;
        if rows.len() < needed {
            return Ok(Vec::new());
        }
        rows.truncate(chunk);
        Ok(rows)
    }

    fn recent(
        &self,
        character: &str,
        conversation: &str,
        limit: usize,
    ) -> Result<Vec<Message>, String> {
        let v = aone_app::telemetry_runtime::measure_result("chat_store", "recent", None, Vec::new(), || -> Result<Vec<Value>, String> {
            if !self.owns(character, conversation)? {
                return Ok(Vec::new());
            }
            let con = self.con();
            let checkpoint: Option<(i64, String)> = con
                .query_row(
                    "SELECT id, content FROM messages WHERE character_id=? AND conversation_id=? AND role='system' AND content LIKE '[KIRA_SESSION_COMPACTED %' ORDER BY id DESC LIMIT 1",
                    params![character, conversation],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(e)?;
            let (after_id, mut rows) = if let Some((id, content)) = checkpoint {
                let summary = content
                    .split_once('\n')
                    .map(|(_, summary)| summary.to_owned())
                    .unwrap_or_default();
                let mut rows = vec![json!({"role":"assistant","content":summary})];
                // Auto compaction runs after the turn's question is saved but leaves it out of
                // the summary, so keep it or its reply would later stand without a question.
                let pending: Option<(String, String)> = con
                    .query_row(
                        "SELECT role, content FROM messages WHERE character_id=? AND conversation_id=? AND id<? ORDER BY id DESC LIMIT 1",
                        params![character, conversation, id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .map_err(e)?;
                if let Some((role, content)) = pending.filter(|(role, _)| role == "user") {
                    rows.push(json!({"role": role, "content": content}));
                }
                (id, rows)
            } else {
                (0, Vec::new())
            };
            let mut statement = con
                .prepare("SELECT role, content FROM (SELECT id, role, content FROM messages WHERE character_id=? AND conversation_id=? AND id>? ORDER BY id DESC LIMIT ?) ORDER BY id ASC")
                .map_err(e)?;
            let message_rows = statement
                .query_map(
                    params![character, conversation, after_id, limit.clamp(1, 100_000) as i64],
                    |row| Ok(json!({"role": row.get::<_, String>(0)?, "content": row.get::<_, String>(1)?})),
                )
                .map_err(e)?;
            rows.extend(message_rows.collect::<Result<Vec<_>, _>>().map_err(e)?);
            Ok(rows)
        })?;
        Ok(v.iter()
            .filter_map(|m| Some(Message::new(m["role"].as_str()?, m["content"].as_str()?)))
            .collect())
    }
}

const AUTO_TITLE_CANDIDATE_MESSAGES: i64 = 8;
const AUTO_TITLE_CANDIDATE_CHARS: i64 = 512;
const PLACEHOLDER_TITLES: &[&str] = &[
    "", "New chat", "New Chat", "New conversation", "گفتگوی تازه", "گفتگوی جدید",
];

/// A short title from a user message; greetings and request boilerplate are not useful topics.
pub(super) fn topic_title(text: &str) -> Option<String> {
    let mut line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.starts_with('/') {
        return None;
    }
    const LEADING_FILLERS: &[&str] = &[
        "میشه کمکم کنی", "میشه لطفا", "میشه لطفاً", "می‌خوام", "میخوام",
        "می خواهم", "می‌خواهم", "میخواهم", "لطفاً", "لطفا", "سلام",
        "could you help me", "can you help me", "could you", "can you",
        "please", "i want to", "i need", "help me", "tell me about", "hello", "hi",
    ];
    loop {
        let lower = line.to_ascii_lowercase();
        let Some(prefix) = LEADING_FILLERS.iter().find(|prefix| {
            lower
                .strip_prefix(&prefix.to_ascii_lowercase())
                .is_some_and(|remainder| {
                    remainder.is_empty()
                        || remainder.chars().next().is_some_and(|character| {
                            character.is_whitespace()
                                || matches!(character, ',' | '.' | ':' | '؛' | '،' | '!' | '?' | '؟')
                        })
                })
        }) else {
            break;
        };
        line = line[prefix.len()..]
            .trim_start_matches(|character: char| {
                character.is_whitespace() || matches!(character, ',' | '.' | ':' | '؛' | '،' | '!' | '?' | '؟')
            })
            .to_owned();
    }
    if line.chars().count() < 8 || line.starts_with('/') {
        return None;
    }
    let mut title: String = line.chars().take(40).collect();
    if line.chars().count() > 40 {
        if let Some(space) = title.rfind(' ').filter(|space| *space > 20) {
            title.truncate(space);
        }
        title.push('…');
    }
    Some(title)
}

/// Reproduces the old first-message-only title so existing installations can safely
/// recognize legacy auto titles without mistaking owner-renamed titles for generated ones.
fn legacy_topic_title(text: &str) -> Option<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() < 8 || line.starts_with('/') {
        return None;
    }
    let mut title: String = line.chars().take(40).collect();
    if line.chars().count() > 40 {
        if let Some(space) = title.rfind(' ').filter(|space| *space > 20) {
            title.truncate(space);
        }
        title.push('…');
    }
    Some(title)
}

fn topic_score(text: &str) -> usize {
    const STOP_WORDS: &[&str] = &[
        "من", "می", "میخوام", "می‌خوام", "میخواهم", "می‌خواهم", "و", "در", "به",
        "برای", "از", "با", "که", "را", "این", "اون", "آن", "یک", "یه", "هم", "همه",
        "لطفا", "لطفاً", "میشه", "کمکم", "کنی", "کن", "بهم", "درباره", "مورد",
        "the", "a", "an", "and", "or", "to", "for", "of", "in", "on", "with",
        "please", "can", "could", "you", "i", "me", "my", "help", "want", "need",
        "tell", "about", "is", "are", "what", "how",
    ];
    let mut unique = std::collections::BTreeSet::new();
    for word in text.split_whitespace() {
        let term = word.trim_matches(|character: char| !character.is_alphanumeric());
        if term.is_empty() {
            continue;
        }
        let term = term.to_lowercase();
        if !STOP_WORDS.contains(&term.as_str()) {
            unique.insert(term);
        }
    }
    unique.len().saturating_mul(10).saturating_add(text.chars().count().min(40))
}

/// Recompute a bounded title from the first few user turns. This runs inside the message
/// transaction and never invokes a model or scans the full transcript.
fn refresh_auto_title(
    tx: &rusqlite::Transaction<'_>,
    character: &str,
    conversation: &str,
) -> Result<(), String> {
    let (current_title, source): (String, Option<String>) = tx
        .query_row(
            "SELECT title, CASE WHEN json_valid(metadata) THEN json_extract(metadata,'$.title_source') END
             FROM conversations WHERE id=? AND character_id=?",
            params![conversation, character],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(e)?;

    if source.as_deref().is_some_and(|source| source != "auto") {
        return Ok(());
    }
    let is_placeholder = PLACEHOLDER_TITLES.contains(&current_title.as_str());
    let mut statement = tx
        .prepare(
            "SELECT substr(content, 1, ?) FROM messages
             WHERE character_id=? AND conversation_id=? AND role='user'
             ORDER BY id ASC LIMIT ?",
        )
        .map_err(e)?;
    let messages = statement
        .query_map(
            params![AUTO_TITLE_CANDIDATE_CHARS, character, conversation, AUTO_TITLE_CANDIDATE_MESSAGES],
            |row| row.get::<_, String>(0),
        )
        .map_err(e)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(e)?;

    // Existing installations have no source marker. Treat a title as auto-generated only
    // when it exactly matches the legacy first-message title; every other custom title is manual.
    if source.is_none() && !is_placeholder {
        let legacy_title = messages.iter().find_map(|message| legacy_topic_title(message));
        if legacy_title.as_deref() != Some(current_title.as_str()) {
            return Ok(());
        }
    }

    let candidate = messages
        .iter()
        .filter_map(|message| topic_title(message).map(|title| (topic_score(message), title)))
        .max_by_key(|(score, _)| *score)
        .map(|(_, title)| title);
    let Some(candidate) = candidate else {
        return Ok(());
    };

    if candidate != current_title || source.as_deref() != Some("auto") {
        tx.execute(
            "UPDATE conversations
             SET title=?,
                 metadata=json_set(CASE WHEN json_valid(metadata) THEN metadata ELSE '{}' END,'$.title_source','auto')
             WHERE id=? AND character_id=?",
            params![candidate, conversation, character],
        )
        .map_err(e)?;
    }
    Ok(())
}

#[cfg(test)]
mod topic_title_tests {
    use super::*;
    use crate::chat::ChatStore;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn store(label: &str) -> (SqliteChatStore, PathBuf) {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("aone-auto-title-{label}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let store = SqliteChatStore::open(&root.join("chat.db")).unwrap();
        (store, root)
    }

    fn title(store: &SqliteChatStore, conversation: &str) -> String {
        store.list_conversations("kira", &[]).unwrap().into_iter()
            .find(|item| item["id"] == conversation)
            .and_then(|item| item["title"].as_str().map(str::to_owned))
            .unwrap()
    }

    #[test]
    fn greetings_and_commands_do_not_name_a_tab() {
        assert_eq!(topic_title("سلام"), None);
        assert_eq!(topic_title("History of the Roman Empire").as_deref(), Some("History of the Roman Empire"));
        assert_eq!(topic_title("High performance Rust").as_deref(), Some("High performance Rust"));
        assert_eq!(topic_title("Hi, configure Rust tooling for Windows").as_deref(), Some("configure Rust tooling for Windows"));
        assert_eq!(topic_title("/compact now"), None);
        assert_eq!(topic_title("برنامهٔ   سفر شیراز").as_deref(), Some("برنامهٔ سفر شیراز"));
        assert_eq!(topic_title("لطفاً می‌خوام درباره‌ی سفر سه روزه به شیراز بدونم").as_deref(), Some("درباره‌ی سفر سه روزه به شیراز بدونم"));
        assert!(topic_title(&"کلمه ".repeat(20)).unwrap().ends_with('…'));
    }

    #[test]
    fn automatic_title_improves_as_the_first_topic_turns_arrive() {
        let (store, root) = store("refine");
        store.create_conversation("kira", "conv-refine", "", &json!({})).unwrap();
        store.append_turn("kira", "conv-refine", "user",
            "می‌خوام کمکم کنی درباره برنامه ریزی", "turn-1").unwrap();
        let initial = title(&store, "conv-refine");
        store.append_turn("kira", "conv-refine", "user",
            "برای سفر سه روزه به شیراز در تعطیلات نوروز برنامه می‌خواهم", "turn-2").unwrap();
        let refined = title(&store, "conv-refine");
        assert_ne!(refined, initial);
        assert!(refined.contains("سفر") && refined.contains("شیراز"));
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manually_renamed_title_is_never_overwritten_by_auto_refinement() {
        let (store, root) = store("manual");
        store.create_conversation("kira", "conv-manual", "", &json!({})).unwrap();
        store.append_turn("kira", "conv-manual", "user",
            "می‌خوام کمکم کنی درباره برنامه ریزی", "turn-1").unwrap();
        store.update_conversation("kira", "conv-manual", Some("عنوان انتخابی مالک"), None).unwrap();
        store.append_turn("kira", "conv-manual", "user",
            "برای سفر سه روزه به شیراز در تعطیلات نوروز برنامه می‌خواهم", "turn-2").unwrap();
        assert_eq!(title(&store, "conv-manual"), "عنوان انتخابی مالک");
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn repeated_role_delivery_with_the_same_turn_id_is_idempotent() {
        let (store, root) = store("idempotent-turn");
        store.create_conversation("kira", "conv-idempotent", "Voice (Live)", &json!({})).unwrap();
        let first = store.append_turn("kira", "conv-idempotent", "user", "spoken turn", "live-42").unwrap();
        let replay = store.append_turn("kira", "conv-idempotent", "user", "spoken turn", "live-42").unwrap();
        assert_eq!(replay, first);
        let assistant = store.append_turn("kira", "conv-idempotent", "assistant", "spoken answer", "live-42").unwrap();
        assert_ne!(assistant, first);
        assert_eq!(store.recent("kira", "conv-idempotent", 10).unwrap().len(), 2);
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn custom_conversation_title_without_auto_marker_is_preserved() {
        let (store, root) = store("custom");
        store.create_conversation("kira", "conv-custom", "Manual title", &json!({})).unwrap();
        store.append_turn("kira", "conv-custom", "user",
            "برای سفر سه روزه به شیراز در تعطیلات نوروز برنامه می‌خواهم", "turn-1").unwrap();
        assert_eq!(title(&store, "conv-custom"), "Manual title");
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }
}
