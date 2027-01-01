// Transcript rendering and attachment helpers for ChatWorkspace.
import React, { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { AOneMark } from "../components/AOneMark.jsx";
import { Icon } from "../components/Icon.jsx";
import { stripInternalEmotionPrefix } from "./display-text.js";
import { mergeSupplementalMessages } from "./message-threading.js";
import { parseStoredTimestamp } from "./timestamps.js";
import { scrollTopForAnchor } from "./scroll-anchor.js";
import { IS_ANDROID } from "../platform/is-android.js";

export const EMOJI_RUN = /((?:\p{Extended_Pictographic}(?:\uFE0F|\u200D\p{Extended_Pictographic}|[\u{1F3FB}-\u{1F3FF}])*)+)/u;
export function neonEmoji(text) {
  if (typeof text !== "string" || !text) return text;
  return text.split(EMOJI_RUN).map((part, i) => i % 2 ? <span className="aone-neon-emoji" key={i}>{part}</span> : part);
}


/** Text with ``` fences shown as code blocks; an unclosed fence (still streaming) counts as code. */
export function messageBody(text) {
  if (typeof text !== "string" || !text.includes("```")) return <p dir="auto">{neonEmoji(text)}</p>;
  return text.split(/```/).map((part, index) => {
    if (index % 2 === 0) {
      const plain = part.replace(/^\n+|\n+$/g, "");
      return plain ? <p dir="auto" key={index}>{neonEmoji(plain)}</p> : null;
    }
    const [, language = "", code = part] = /^([\w+#.-]*)\r?\n([\s\S]*)$/.exec(part) || [];
    const body = code.replace(/\n$/, "");
    return <div className="aone-code" dir="ltr" key={index}>
      <div className="aone-code__head"><span>{language || "code"}</span>
        <button type="button" aria-label="Copy code" title="Copy code" onClick={() => void navigator.clipboard?.writeText(body)}><Icon name="copy" /></button></div>
      <pre><code>{body}</code></pre>
    </div>;
  });
}

export function listOf(value) {
  if (Array.isArray(value)) return value;
  if (!value || typeof value !== "object") return [];
  for (const key of ["items", "results", "messages", "conversations", "sessions", "posts"]) {
    if (Array.isArray(value[key])) return value[key];
  }
  if (["id", "character_id", "session_id", "conversation_id", "message_id"].some(key => value[key] !== undefined)) {
    return [value];
  }
  return Object.entries(value).map(([id, item]) => {
    if (item && typeof item === "object" && !Array.isArray(item)) return { id, ...item };
    return { id, name: String(item ?? id) };
  });
}

export function conversationIdOf(item) {
  return String(item?.conversation_id || item?.id || item?.uuid || "");
}

export function sessionActivationSucceeded(result, expectedSessionId) {
  if (result === true) return true;
  return Boolean(result && typeof result === "object"
    && String(result.session_id || "") === String(expectedSessionId || ""));
}

export const IMAGE_ATTACHMENT_EXTENSIONS = new Set([".png", ".jpg", ".jpeg", ".webp", ".gif"]);
export const SUPPORTED_ATTACHMENT_EXTENSIONS = new Set([
  ...IMAGE_ATTACHMENT_EXTENSIONS,
  ".txt", ".md", ".rst", ".json", ".jsonl", ".csv", ".tsv", ".log", ".py", ".pyi", ".js", ".jsx", ".ts", ".tsx",
  ".html", ".htm", ".css", ".scss", ".xml", ".yaml", ".yml", ".toml", ".ini", ".cfg", ".conf", ".bat", ".cmd",
  ".ps1", ".sh", ".sql", ".java", ".kt", ".kts", ".c", ".h", ".cpp", ".hpp", ".cs", ".go", ".rs", ".php",
  ".rb", ".swift", ".dart", ".vue", ".svelte", ".gradle", ".properties"
]);
export const MAX_ATTACHMENT_COUNT = 5;
// The IPC envelope is capped at 8 MiB. Keep attachment JSON comfortably below
// that cap after image base64 expansion and the surrounding Chat payload.
export const MAX_ATTACHMENT_TOTAL_BYTES = 3 * 1024 * 1024;
export const MAX_IMAGE_ATTACHMENT_BYTES = 3 * 1024 * 1024;
export const MAX_FILE_ATTACHMENT_BYTES = 2 * 1024 * 1024;
export const MAX_ATTACHMENT_WIRE_BYTES = 5 * 1024 * 1024;
export const ATTACHMENT_ACCEPT = "image/png,image/jpeg,image/gif,image/webp,.txt,.md,.rst,.json,.jsonl,.csv,.tsv,.log,.py,.pyi,.js,.jsx,.ts,.tsx,.html,.htm,.css,.scss,.xml,.yaml,.yml,.toml,.ini,.cfg,.conf,.bat,.cmd,.ps1,.sh,.sql,.java,.kt,.kts,.c,.h,.cpp,.hpp,.cs,.go,.rs,.php,.rb,.swift,.dart,.vue,.svelte,.gradle,.properties";
export const CHAT_MESSAGE_PAGE_SIZE = 300;

export function readFileAsBase64(file, displayName = file?.name || "attachment") {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("Could not read " + displayName));
    reader.onload = () => {
      const dataUrl = String(reader.result || "");
      const separator = dataUrl.indexOf(",");
      if (separator < 0) reject(new Error("Invalid file encoding: " + displayName));
      else resolve(dataUrl.slice(separator + 1));
    };
    reader.readAsDataURL(file);
  });
}

export async function readFileAsText(file, displayName = file?.name || "attachment") {
  try {
    return await file.text();
  } catch {
    throw new Error("Could not extract text from " + displayName);
  }
}

export function normalizeMessage(item, index) {
  const roleValue = String(item?.role || item?.speaker || item?.author || item?.type || "").toLowerCase();
  const metadata = item?.metadata && typeof item.metadata === "object" ? item.metadata : {};
  const rawText = item?.text ?? item?.content ?? item?.message ?? item?.body ?? "";
  const contentText = typeof rawText === "string" ? rawText : String(rawText ?? "");
  const compaction = /^\[KIRA_SESSION_COMPACTED input=(\d+) output=(\d+)\]\r?\n?/.exec(contentText);
  const role = compaction ? "system" : (roleValue.includes("user") || roleValue === "human" ? "user" : "assistant");
  const attachmentItems = Array.isArray(item?.attachments) ? item.attachments :
    Array.isArray(metadata.attachments) ? metadata.attachments : [];
  const storedMarkers = [...contentText.matchAll(/\[(فایل|تصویر) ضمیمه:\s*([^\]]+)\]/g)];
  const normalizedAttachments = attachmentItems.length > 0
    ? attachmentItems.map((attachment, attachmentIndex) => ({
      name: String(attachment?.name || attachment?.filename || "attachment-" + (attachmentIndex + 1)),
      kind: String(attachment?.kind || "file")
    }))
    : storedMarkers.map(match => ({
      name: String(match[2] || "attachment"),
      kind: match[1] === "تصویر" ? "image" : "file"
    }));
  const originalText = typeof metadata.original_text === "string"
    ? metadata.original_text
    : contentText.split(/\n\n\[(?:فایل|تصویر) ضمیمه:/, 1)[0];
  return {
    id: String(item?.id ?? item?.message_id ?? item?.uuid ?? "message-" + index),
    role,
    text: compaction ? "" : (role === "assistant" ? stripInternalEmotionPrefix(originalText) : originalText),
    kind: compaction ? "compaction" : String(item?.kind || metadata.kind || ""),
    compactionInputTokens: compaction ? Number(compaction[1]) : 0,
    compactionOutputTokens: compaction ? Number(compaction[2]) : 0,
    turnId: String(metadata.turn_id || metadata.request_id || item?.turn_id || item?.turnId || item?.request_id || ""),
    attachments: normalizedAttachments,
    attachmentCount: normalizedAttachments.length || Number(metadata.attachment_count || item?.attachmentCount || 0) || (metadata.has_attachments ? 1 : 0),
    createdAt: item?.created_at || item?.timestamp || item?.time || item?.createdAt || null
  };
}

export function formatTime(value, locale) {
  if (!value) return "";
  const date = parseStoredTimestamp(value);
  if (Number.isNaN(date.getTime())) return "";
  return new Intl.DateTimeFormat(locale === "fa" ? "fa-IR" : "en-US", {
    hour: "2-digit", minute: "2-digit"
  }).format(date);
}

// Memoized: typing in the composer and every streamed token re-render the list, and re-parsing
// each visible message there cost a frame. `text` only changes with `locale`.
const MessageRow = React.memo(/** @param {any} props */ function MessageRow({ message, index, locale, text, act }) {
  return <article className={"aone-message aone-message--" + message.role + (message.streaming ? " is-streaming" : "")}
    data-virtual-index={index}>
    {message.role === "assistant" && <AOneMark size="small" />}
    <div className="aone-message__body">
      <div className="aone-message__bubble">
        {message.kind && message.kind !== "assistant" && <div className="aone-message__meta">
          <span className={"aone-message-kind aone-message-kind--" + message.kind}>{message.kind === "error" ? (locale === "fa" ? "خطا" : "Error") : message.kind === "local" ? (locale === "fa" ? "محلی" : "Local") : (locale === "fa" ? "پیام سیستم" : "System")}</span>
        </div>}
        {messageBody(message.role === "assistant" ? stripInternalEmotionPrefix(message.text) : message.text)}
        {message.attachments?.length > 0 ? <div className="aone-message-attachments">
          {message.attachments.map((attachment, attachmentIndex) =>
            attachment.kind === "image" && attachment.mime === "image/png" && typeof attachment.b64 === "string" && attachment.b64.length > 0
              ? <img className="aone-message-screenshot" key={message.id + "-image-" + attachmentIndex}
                src={"data:image/png;base64," + attachment.b64} alt={attachment.name || "Screen capture"} />
              : <span key={attachment.name + attachmentIndex}><Icon name="clip" /> {attachment.name}</span>
          )}
        </div> : message.attachmentCount > 0 ? <div className="aone-message-attachments"><span><Icon name="clip" /> {message.attachmentCount} {text.attachment}</span></div> : null}
      </div>
      <div className="aone-message__foot">
        {message.createdAt && <time>{formatTime(message.createdAt, locale)}{message.role === "user" ? " ✓✓" : ""}</time>}
        {!message.streaming && <div className="aone-message-actions">
          <button type="button" onClick={() => void act("copy", message)} title={text.actionCopy} aria-label={text.actionCopy}><Icon name="copy" /></button>
          {message.role === "user" && message.turnId &&
            <button type="button" onClick={() => void act("edit", message)} title={text.actionEdit} aria-label={text.actionEdit}><Icon name="edit" /></button>}
          {message.role === "assistant" && message.turnId && !message.threadOnly &&
            <button type="button" onClick={() => void act("regenerate", message)} title={text.actionRegenerate} aria-label={text.actionRegenerate}><Icon name="refresh" /></button>}
          {IS_ANDROID && message.role === "assistant" && <button type="button" onClick={() => void act("speak", message)} title={text.actionSpeak} aria-label={text.actionSpeak}><Icon name="speaker" /></button>}
        </div>}
      </div>
    </div>
    {message.role === "user" && <span className="aone-user-avatar" aria-hidden="true">●</span>}
  </article>;
}, (a, b) => a.message === b.message && a.index === b.index && a.locale === b.locale);

export function VirtualMessageList({ messages, supplementalMessages = [], streamingText, locale, onNearBottom, onMessageAction, text, conversationId }) {
  const viewportRef = useRef(null);
  const previousConversationRef = useRef(conversationId);
  const heightsRef = useRef(new Map());
  const [viewport, setViewport] = useState({ top: 0, height: 520 });
  const [measureVersion, setMeasureVersion] = useState(0);
  const stickToBottom = useRef(true);
  const didInitialScroll = useRef(false);
  const actionRef = useRef(onMessageAction);
  actionRef.current = onMessageAction;
  const act = useCallback((action, message) => actionRef.current?.(action, message), []);
  // Keep the persisted/supplemental transcript stable while stream chunks arrive.
  // Rebuilding this array and its text Set for every token made long chats O(history) per frame.
  const rendered = useMemo(
    () => mergeSupplementalMessages(messages, supplementalMessages),
    [messages, supplementalMessages]
  );
  const hasStreaming = Boolean(streamingText);
  const itemCount = rendered.length + (hasStreaming ? 1 : 0);
  const renderedRef = useRef(rendered);
  const streamingRef = useRef(hasStreaming);
  const anchorRef = useRef(null);
  const anchorConversationRef = useRef(conversationId);
  if (anchorConversationRef.current !== conversationId) {
    anchorConversationRef.current = conversationId;
    anchorRef.current = null;
  }
  renderedRef.current = rendered;
  streamingRef.current = hasStreaming;

  useEffect(() => {
    if (previousConversationRef.current === conversationId) return;
    previousConversationRef.current = conversationId;
    heightsRef.current.clear();
    didInitialScroll.current = false;
    stickToBottom.current = true;
    anchorRef.current = null;
    const element = viewportRef.current;
    if (element) element.scrollTop = 0;
    setViewport(current => ({ top: 0, height: current.height }));
    setMeasureVersion(version => version + 1);
  }, [conversationId]);

  const offsets = useMemo(() => {
    const values = [0];
    for (let i = 0; i < itemCount; i += 1) {
      const id = i === rendered.length ? "__streaming__" : rendered[i]?.id;
      values.push(values[i] + (heightsRef.current.get(id) || 124));
    }
    return values;
  }, [rendered, itemCount, measureVersion]);

  useEffect(() => {
    const element = viewportRef.current;
    if (!element) return undefined;
    const update = event => {
      // Only scrolling decides whether we follow the newest message. A resize that happens while
      // the reader is at the bottom (late row heights, the keyboard) is not them leaving it.
      if (event?.type === "scroll") {
        stickToBottom.current = element.scrollHeight - element.scrollTop - element.clientHeight < 150;
      } else if (stickToBottom.current) {
        element.scrollTop = element.scrollHeight;
      }

      if (IS_ANDROID) {
        // Keep the first visible message fixed when older history is prepended or row heights change.
        const bounds = element.getBoundingClientRect();
        let anchor = null;
        for (const node of element.querySelectorAll("[data-virtual-index]")) {
          const rect = node.getBoundingClientRect();
          if (rect.bottom <= bounds.top) continue;
          const index = Number(node.getAttribute("data-virtual-index"));
          const item = index >= 0 && index < renderedRef.current.length
            ? renderedRef.current[index]
            : index === renderedRef.current.length && streamingRef.current
              ? { id: "__streaming__" }
              : null;
          if (item?.id) {
            anchor = { id: item.id, top: rect.top - bounds.top };
            break;
          }
        }
        anchorRef.current = anchor;
      }

      setViewport({ top: element.scrollTop, height: element.clientHeight });
      onNearBottom?.(stickToBottom.current);
    };
    update();
    element.addEventListener("scroll", update, { passive: true });
    const resize = typeof ResizeObserver !== "undefined" ? new ResizeObserver(update) : null;
    if (resize) resize.observe(element);
    return () => {
      element.removeEventListener("scroll", update);
      resize?.disconnect();
    };
  }, [onNearBottom]);

  useEffect(() => {
    const element = viewportRef.current;
    if (!element || typeof ResizeObserver === "undefined") return undefined;
    const observer = new ResizeObserver(entries => {
      let changed = false;
      for (const entry of entries) {
        const node = entry.target;
        const index = Number(node.getAttribute("data-virtual-index"));
        const item = index === rendered.length && hasStreaming
          ? { id: "__streaming__" }
          : rendered[index];
        if (!item) continue;
        // contentRect excludes the row's vertical padding; spacers replace the whole row.
        const height = Math.ceil(node.getBoundingClientRect().height);
        if (height > 0 && heightsRef.current.get(item.id) !== height) {
          heightsRef.current.set(item.id, height);
          changed = true;
        }
      }
      if (changed) setMeasureVersion(version => version + 1);
    });
    const observeNode = node => {
      if (!node || node.nodeType !== 1) return;
      if (node.matches?.("[data-virtual-index]")) observer.observe(node);
      node.querySelectorAll?.("[data-virtual-index]").forEach(child => observer.observe(child));
    };
    element.querySelectorAll("[data-virtual-index]").forEach(node => observer.observe(node));
    // Virtualized rows are replaced as the user scrolls. Observe every newly mounted row too.
    const mutations = typeof MutationObserver !== "undefined"
      ? new MutationObserver(records => {
        for (const record of records) {
          record.addedNodes.forEach(observeNode);
        }
      })
      : null;
    mutations?.observe(element, { childList: true, subtree: true });
    return () => {
      mutations?.disconnect();
      observer.disconnect();
    };
  }, [rendered, hasStreaming]);

  useLayoutEffect(() => {
    if (!IS_ANDROID || stickToBottom.current) return;
    const element = viewportRef.current;
    const anchor = anchorRef.current;
    if (!element || !anchor) return;
    const index = rendered.findIndex(item => String(item?.id || "") === String(anchor.id));
    if (index < 0) return;
    const target = scrollTopForAnchor(offsets, index, anchor.top);
    if (target !== null && Math.abs(element.scrollTop - target) > 1) {
      element.scrollTop = target;
    }
  }, [rendered, offsets, measureVersion, conversationId]);

  useEffect(() => {
    const element = viewportRef.current;
    if (element && (!didInitialScroll.current || stickToBottom.current)) {
      element.scrollTop = element.scrollHeight;
      didInitialScroll.current = true;
    }
  }, [itemCount, streamingText, conversationId, measureVersion]);

  let start = 0;
  while (start < itemCount && offsets[start + 1] < viewport.top) start += 1;
  const overscan = 5;
  start = Math.max(0, start - overscan);
  let end = start;
  const edge = viewport.top + viewport.height;
  while (end < itemCount && offsets[end] < edge) end += 1;
  end = Math.min(itemCount, end + overscan);

  return <div className="aone-message-viewport" ref={viewportRef} role="log" aria-live="polite" aria-relevant="additions text">
    <div className="aone-message-spacer" style={{ height: offsets[start] || 0 }} />
    {Array.from({ length: Math.max(0, end - start) }, (_, localIndex) => {
      const index = start + localIndex;
      const message = index === rendered.length && hasStreaming
        ? { id: "__streaming__", role: "assistant", text: streamingText, createdAt: null, streaming: true }
        : rendered[index];
      if (!message) return null;
      if (message.kind === "compaction") {
        const formatCount = value => value >= 1000 ? (value / 1000).toFixed(1).replace(/\.0$/, "") + "K" : String(value);
        return <article className="aone-compaction-event" key={message.id} data-virtual-index={index}>
          <span className="aone-compaction-event__line" />
          <span className="aone-compaction-event__label">
            {locale === "fa" ? "نشست فشرده شد" : "Session compacted"}
            <span> · ~{formatCount(message.compactionInputTokens)} in · ~{formatCount(message.compactionOutputTokens)} out</span>
          </span>
          <span className="aone-compaction-event__line" />
        </article>;
      }
      return <MessageRow key={message.id} message={message} index={index} locale={locale} text={text} act={act} />;
    })}
    <div className="aone-message-spacer" style={{ height: Math.max(0, offsets[itemCount] - offsets[end]) }} />
  </div>;
}
