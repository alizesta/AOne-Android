import { useCallback, useEffect, useState } from "react";
import { GlassButton, GlassField } from "@aone/glass";
import type { SettingsDomainClient } from "./domain-client";

type Dict = Record<string, unknown>;
const record = (value: unknown): Dict => value && typeof value === "object" ? value as Dict : {};
const message = (error: unknown) => error instanceof Error ? error.message : String(error);

const VERSION = "0.1.0";
const ANDROID_BUILD_NUMBER = String(import.meta.env.VITE_ANDROID_BUILD_NUMBER ?? "").trim();
/* Newest first. Add a line here when a change reaches the owner. */
const UPDATES: Array<{ date: string; fa: string[]; en: string[] }> = [
  {
    date: "2026-12-31",
    fa: ["شمارهٔ بیلد اندروید در بخش «راهنما و درباره» نمایش داده می‌شود",
      "کلید Enter در کادر پیام خط جدید می‌سازد؛ ارسال فقط با دکمهٔ ارسال انجام می‌شود"],
    en: ["Android build number is shown in Help & About",
      "Enter inserts a new line in the composer; send with the Send button"]
  },
  {
    date: "2026-12-28",
    fa: ["دکمه‌ی «تست سلامت»: کلیدها، لایو، دیدن صفحه و موس را خودش بررسی می‌کند",
      "عکس‌های صفحه سبک‌تر فرستاده می‌شوند، پس دیدن صفحه سریع‌تر است",
      "کلیک روی دکمه‌های ویندوز از روی خود اجزا، دقیق‌تر از مختصات",
      "حافظه‌ی هر بازی: یادش می‌ماند کجا گیر کرده بودی"],
    en: ["Health check button: tests keys, Live, screen capture and the mouse",
      "Lighter screenshots, so AOne sees the screen sooner",
      "Windows buttons are pressed as real controls, not by pixel guess",
      "Per-game memory: it remembers where you were stuck"]
  },
  {
    date: "2026-12-22",
    fa: ["ظاهر تازه‌ی تنظیمات با تم بنفش و فونت وزیرمتن", "خلوت‌شدن تب‌ها و مرتب‌شدن بخش کلیدها",
      "صفحه‌ی جدید لاگ خطاها و به‌روزرسانی‌ها", "حذف بخش خبرها"],
    en: ["New violet settings look with the Vazirmatn font", "Leaner tabs and a reordered Keys tab",
      "New error log and updates page", "News section removed"]
  }
];

const LEVELS = [
  { value: "all", fa: "همه", en: "All" },
  { value: "error", fa: "خطا", en: "Errors" },
  { value: "warning", fa: "هشدار", en: "Warnings" }
];

interface Row { time: string; level: string; text: string }

type Pair = [fa: string, en: string];
interface Check { id: string; status: string; code: string; detail: string; ms: number }
interface Step { name: string; count: number; median_ms: number; max_ms: number }
interface Health { checks: Check[]; timings: Step[] }

const CHECKS: Record<string, Pair> = {
  keys: ["کلیدهای گوگل", "Google keys"],
  chat: ["مدل چت", "Chat model"],
  analyst: ["مشاور هلیوم", "Helium consult"],
  live: ["اتصال لایو", "Live connection"],
  screen: ["دیدن صفحه", "Screen capture"],
  controls: ["خواندن دکمه‌های ویندوز", "Windows controls"],
  pointer: ["کنترل موس", "Mouse control"],
  web_search: ["جست‌وجوی وب", "Web search"]
};

const STATUSES: Record<string, Pair> = {
  ok: ["سالم", "OK"], warn: ["هشدار", "Warning"], fail: ["مشکل دارد", "Failed"], skip: ["بررسی نشد", "Skipped"]
};

const ADVICE: Record<string, Pair> = {
  no_key: ["در تنظیمات، تب کلیدها، یک کلید گوگل اضافه و روشن کن.", "Add and switch on a Google key on the Keys tab."],
  keys_partial: ["بعضی از کلیدها کار نمی‌کنند.", "Some keys do not work."],
  needs_key: ["اول مشکل کلیدها را رفع کن.", "Fix the key problem first."],
  keys_rejected: ["گوگل کلید را رد کرد؛ روشن‌بودن وی‌پی‌ان و درستی کلید را بررسی کن.", "Google rejected the key; check your VPN and the key."],
  rate_limited: ["سهمیه‌ی رایگان فعلاً تمام شده؛ کمی بعد دوباره تست کن.", "The free quota is used up for now; try again later."],
  network: ["به گوگل وصل نشد؛ اینترنت یا وی‌پی‌ان را بررسی کن.", "Could not reach Google; check the internet or VPN."],
  model_failed: ["مدل چت جواب نداد.", "The chat model did not answer."],
  analyst_fallback: ["هلیوم جواب نداد؛ مدل پشتیبان کار می‌کند.", "Helium did not answer; the backup model works."],
  analyst_failed: ["هیچ‌کدام از مدل‌های تحلیل جواب نداد.", "No analysis model answered."],
  live_fallback: ["مدل اصلی لایو وصل نشد؛ مدل پشتیبان کار می‌کند.", "The main Live model did not connect; a backup does."],
  live_failed: ["لایو وصل نشد؛ کلید، سهمیه یا وی‌پی‌ان را بررسی کن.", "Live did not connect; check the key, quota or VPN."],
  screen_failed: ["از صفحه عکس گرفته نشد؛ تنظیمات دیدن صفحه را بررسی کن.", "The screen could not be captured; check the screen settings."],
  controls_empty: ["در پنجره‌ی جلویی دکمه‌ای پیدا نشد.", "No controls were found in the front window."],
  controls_failed: ["دکمه‌های ویندوز خوانده نشد.", "Windows controls could not be read."],
  windows_only: ["فقط روی ویندوز.", "Windows only."],
  kill_switch: ["توقف اضطراری روشن است؛ برنامه را ببند و دوباره باز کن.", "Emergency stop is on; restart the app."],
  input_busy: ["الان کار دیگری از موس استفاده می‌کند.", "Another task is using the mouse right now."],
  pointer_moved: ["اگر موس را تکان دادی، دوباره تست کن.", "If you moved the mouse, run the check again."],
  pointer_failed: ["موس تکان نخورد. اگر موقع تست به موس دست زدی دوباره امتحان کن؛ روی پنجره‌های ادمین ویندوز اجازه نمی‌دهد.",
    "The mouse did not move. Try again without touching it; Windows blocks it over admin windows."],
  search_off: ["با دکمه‌ی کره‌ی زمین در چت روشنش کن.", "Turn it on with the globe button in chat."]
};

const pick = (pair: Pair | undefined, fa: boolean, other = "") => pair ? pair[fa ? 0 : 1] : other;

function toHealth(result: Dict): Health {
  return {
    checks: (Array.isArray(result.checks) ? result.checks : []).map(item => {
      const check = record(item);
      const detail = String(check.detail ?? "");
      const id = String(check.id ?? ""), ms = Number(check.ms ?? 0);
      // A platform without screen capture (Android uses the camera) is not a fault.
      if (id === "screen" && detail.includes("unavailable on this platform")) {
        return { id, status: "skip", code: "windows_only", detail: "", ms };
      }
      return { id, status: String(check.status ?? ""), code: String(check.code ?? ""), detail, ms };
    }),
    timings: (Array.isArray(result.timings) ? result.timings : []) as Step[]
  };
}

/* The same words on screen and in the copied report. */
const checkTitle = (check: Check, fa: boolean) =>
  `${pick(CHECKS[check.id], fa, check.id)}: ${pick(STATUSES[check.status], fa, check.status)}`;
const stepLine = (step: Step, fa: boolean) => fa
  ? `${step.name} — معمولاً ${step.median_ms}ms، بیشترین ${step.max_ms}ms (${step.count} بار)`
  : `${step.name} — median ${step.median_ms}ms, max ${step.max_ms}ms (${step.count}x)`;

function healthReport(health: Health, fa: boolean): string[] {
  return [
    fa ? "تست سلامت" : "Health check",
    ...health.checks.map(check =>
      [checkTitle(check, fa), pick(ADVICE[check.code], fa), check.detail, `${check.ms}ms`].filter(Boolean).join("  |  ")),
    ...health.timings.map(step => stepLine(step, fa))
  ];
}

function toRows(snapshot: Dict): Row[] {
  const source = Array.isArray(snapshot.entries) ? snapshot.entries
    : Array.isArray(snapshot.lines) ? snapshot.lines : [];
  return source.map(entry => {
    if (typeof entry === "string") {
      const level = /\b(fatal|critical|error|warning|warn|info|debug)\b/i.exec(entry)?.[1] || "";
      return { time: "", level: level.toLowerCase(), text: entry };
    }
    const row = record(entry);
    return {
      time: row.ts_ms ? new Date(Number(row.ts_ms)).toLocaleString() : String(row.timestamp ?? ""),
      level: String(row.level ?? "").toLowerCase(),
      text: String(row.message || row.text || row.event || JSON.stringify(entry))
    };
  }).reverse();
}

export function HelpPanel({ client, fa }: { client: SettingsDomainClient; fa: boolean }) {
  const [view, setView] = useState<"log" | "updates">("log");
  const [level, setLevel] = useState("all");
  const [query, setQuery] = useState("");
  const [rows, setRows] = useState<Row[]>([]);
  const [details, setDetails] = useState<Dict | null>(null);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const [health, setHealth] = useState<Health | null>(null);
  const [checking, setChecking] = useState(false);

  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    setStatus("");
    try { await action(); } catch (error) { setStatus(message(error)); } finally { setBusy(false); }
  };

  const load = useCallback(async (nextLevel: string, nextQuery: string) => {
    const snapshot = record(await client.call("console.snapshot", { limit: 500, query: nextQuery, level: nextLevel }));
    setRows(toRows(snapshot));
  }, [client]);

  useEffect(() => { void load("all", "").catch(error => setStatus(message(error))); }, [load]);

  const clear = () => run(async () => {
    const result = record(await client.call("console.clear"));
    if (result.cleared !== true) throw new Error(fa ? "پاک‌سازی تأیید نشد." : "Clearing was not confirmed.");
    setRows([]);
  });

  const loadDetails = () => run(async () => {
    const [diagnostics, telemetry, mcp] = await Promise.all([
      client.call("diagnostics.snapshot"), client.call("telemetry.status"), client.call("mcp.list")
    ]);
    setDetails({ diagnostics: record(diagnostics).snapshot ?? diagnostics, telemetry, mcp });
  });

  const checkHealth = () => run(async () => {
    setChecking(true);
    setHealth(null);
    try { setHealth(toHealth(record(await client.call("health.check")))); }
    finally { setChecking(false); }
  });

  // One copy with both boxes: the error list and the technical details.
  const copyAll = () => run(async () => {
    const [diagnostics, telemetry, mcp] = await Promise.all([
      client.call("diagnostics.snapshot"), client.call("telemetry.status"), client.call("mcp.list")
    ]);
    const all = { diagnostics: record(diagnostics).snapshot ?? diagnostics, telemetry, mcp };
    await navigator.clipboard.writeText([
      ...(health ? [...healthReport(health, fa), ""] : []),
      ...rows.map(row => [row.time, row.text].filter(Boolean).join("  ")),
      "", JSON.stringify(all, null, 2)
    ].join("\n"));
    setStatus(fa ? "همه کپی شد." : "Everything copied.");
  });

  const exportReport = () => run(async () => {
    const tauri = (window as unknown as { __TAURI__?: { dialog?: { save?: (o: Dict) => Promise<string | null> }; fs?: { writeTextFile?: (p: string, c: string) => Promise<void> } } }).__TAURI__;
    const save = tauri?.dialog?.save;
    const write = tauri?.fs?.writeTextFile;
    if (!save || !write) throw new Error(fa ? "خروجی فایل در این میزبان در دسترس نیست." : "File export is unavailable in this Host.");
    const [diagnostics, telemetry] = await Promise.all([client.call("diagnostics.snapshot"), client.call("telemetry.status")]);
    const path = await save({ defaultPath: "aone-diagnostics.json", filters: [{ name: "JSON", extensions: ["json"] }] });
    if (!path) return;
    await write(path, JSON.stringify({
      format: "kira-redacted-diagnostics-v1",
      exported_at: new Date().toISOString(),
      diagnostics: record(diagnostics).snapshot ?? diagnostics,
      telemetry
    }, null, 2));
    setStatus(fa ? "گزارش ذخیره شد." : "Report saved.");
  });

  return <div className="aone-help">
    <div className="aone-help__switch" role="tablist">
      {([["log", fa ? "لاگ خطاها" : "Error log"], ["updates", fa ? "به‌روزرسانی‌ها" : "Updates"]] as const).map(([id, label]) =>
        <button key={id} type="button" role="tab" aria-selected={view === id} onClick={() => setView(id)}>{label}</button>)}
    </div>

    {view === "log" ? <>
      <form className="aone-help__bar" onSubmit={event => { event.preventDefault(); void run(() => load(level, query)); }}>
        <div className="aone-help__levels">
          {LEVELS.map(item => <button key={item.value} type="button" aria-pressed={level === item.value}
            onClick={() => { setLevel(item.value); void run(() => load(item.value, query)); }}>{fa ? item.fa : item.en}</button>)}
        </div>
        <GlassField value={query} dir="auto" placeholder={fa ? "جست‌وجو…" : "Search…"} onChange={event => setQuery(event.target.value)} />
        <GlassButton type="submit" disabled={busy}>{fa ? "بازخوانی" : "Refresh"}</GlassButton>
        <GlassButton type="button" disabled={busy || rows.length === 0} onClick={() => void clear()}>{fa ? "پاک‌کردن" : "Clear"}</GlassButton>
        <GlassButton type="button" disabled={busy} onClick={() => void checkHealth()}>
          {checking ? (fa ? "در حال تست…" : "Checking…") : (fa ? "تست سلامت" : "Health check")}
        </GlassButton>
        <GlassButton type="button" disabled={busy} onClick={() => void copyAll()}>{fa ? "کپی همه" : "Copy all"}</GlassButton>
      </form>
      {checking && <p className="aone-help__empty" role="status">
        {fa ? "کلیدها، لایو، صفحه و موس بررسی می‌شوند؛ تا یک دقیقه طول می‌کشد. به موس دست نزن."
          : "Checking keys, Live, screen and mouse; up to a minute. Leave the mouse alone."}
      </p>}
      {health && <ul className="aone-help__log aone-help__health" aria-label={fa ? "نتیجه‌ی تست سلامت" : "Health check result"}>
        {health.checks.map(check => <li key={check.id} data-level={check.status}>
          <span className="aone-help__dot" />
          <div>
            <strong>{checkTitle(check, fa)}</strong>
            {ADVICE[check.code] && <span>{pick(ADVICE[check.code], fa)}</span>}
            {check.detail && <code dir="auto">{check.detail}</code>}
          </div>
          <time dir="ltr">{check.ms}ms</time>
        </li>)}
        {health.timings.slice(0, 5).map(step => <li key={step.name} data-level="skip">
          <span className="aone-help__dot" />
          <code dir="auto">{stepLine(step, fa)}</code>
        </li>)}
      </ul>}
      <details className="aone-help__details" onToggle={event => { if (event.currentTarget.open && !details) void loadDetails(); }}>
        <summary>{fa ? "جزئیات فنی" : "Technical details"}</summary>
        {details && <pre dir="ltr">{JSON.stringify(details, null, 2)}</pre>}
        <div className="aone-help__levels">
          <GlassButton type="button" disabled={busy} onClick={() => void exportReport()}>{fa ? "خروجی گزارش" : "Export report"}</GlassButton>
          <GlassButton type="button" disabled={busy} onClick={() => void run(async () => { await client.call("telemetry.flush"); await loadDetails(); })}>
            {fa ? "تخلیه صف تله‌متری" : "Flush telemetry"}
          </GlassButton>
        </div>
      </details>
      {rows.length === 0
        ? <p className="aone-help__empty">{fa ? "موردی برای نمایش نیست." : "Nothing to show."}</p>
        : <ul className="aone-help__log">
          {rows.map((row, index) => <li key={index} data-level={row.level}>
            <span className="aone-help__dot" />
            <code dir="auto">{row.text}</code>
            {row.time && <time dir="ltr">{row.time}</time>}
          </li>)}
        </ul>}
    </> : <>
      <p className="aone-help__version">{fa ? "نسخه‌ی ای‌وان" : "AOne version"} <bdi>{VERSION}</bdi></p>
      {ANDROID_BUILD_NUMBER && <p className="aone-help__version">
        {fa ? "شمارهٔ بیلد اندروید" : "Android build"} <bdi>#{ANDROID_BUILD_NUMBER}</bdi>
      </p>}
      {UPDATES.map(update => <section key={update.date} className="aone-help__update">
        <h3><bdi>{update.date}</bdi></h3>
        <ul>{(fa ? update.fa : update.en).map(line => <li key={line}>{line}</li>)}</ul>
      </section>)}
    </>}
    {status && <p className="aone-domain-status" role="status">{status}</p>}
  </div>;
}
