> پیش از هر تغییر، [AGENTS.md](AGENTS.md) را بخوانید.

# Avan (AOne) — Active Tracker

این فایل تنها صف کارهای فعال است. فقط کارهای واقعاً باز، در حال انجام یا نیازمند پذیرش را نگه دارید. کارهای بسته، تکراری یا خارج از دامنه را به صف برنگردانید.

**آخرین بازبینی:** 2026-12-28  
**شاخه:** `new-main`  
**HEAD سورس مبنای بازبینی:** `b8ef460350425a49a6fd2474e07ce46633febd17`  
**بازهٔ بررسی:** ۳۰۹ کامیت پس از `3e034073e5f5275a32d15e1847e7147184ebe53d`

## تغییرات تأییدشده از بازبینی قبلی

- **هویت و نام‌گذاری:** بخش بزرگی از مسیرها و crateها به `aone_*` تغییر کرده، آیکون‌های AOne جای آیکون‌های Kira را گرفته‌اند و build/install scriptها نام جدید گرفته‌اند. نام نمایشی نهایی در این Tracker «Avan (AOne)» ثبت می‌شود؛ شناسه‌های داخلی و مسیر دادهٔ قدیمی فقط برای سازگاری حفظ شوند.
- **Voice:** Piper از محصول حذف شده است؛ ASR محلی باقی می‌ماند و صدای پاسخ از Gemini Cloud TTS می‌آید. اگر Cloud TTS توکن را با HTTP 401 رد کند، توکن cache‌شده فوراً پاک می‌شود تا درخواست بعدی توکن ردشده را دوباره مصرف نکند.
- **Vision/Eye:** وقتی Eye خاموش است، `vision_runtime` اکنون راهنمای کوتاه Disabled می‌دهد و Snapshot کامل زنده را به هر پیام Chat اضافه نمی‌کند؛ مسیر Vision فعال حفظ شده است.
- **Desktop / Harness:** ابزار `desktop_analyze` برای تحلیل تازهٔ Screenshot اضافه شده؛ فقط مشاهده/تحلیل می‌کند و اجازهٔ کلیک یا کنترل ندارد. `desktop_task` همچنان مسیر اجرای چندمرحله‌ای است.
- **Memory/Storage:** ذخیرهٔ یک پیام Chat به یک تراکنش SQLite تبدیل شده؛ چند اصلاح در بازیابی Settings، نگه‌داری backupهای Brain و journal مربوط به Emotion انجام شده‌اند. Memory همچنان نیازمند اثبات end-to-end در باگ 120 است.
- **معماری Provider:** Google-only planner فعلی تصمیم آگاهانهٔ محصول است؛ نبود UI افزودن Provider دیگر باگ محسوب نمی‌شود. استثناهای لایه‌ای OPT-022/023 از قبل ثبت شده‌اند و در این بازبینی کار جدیدی برایشان باز نمی‌شود.
- **Chat و UI:** مسیرهای انتخاب مدل، effort، compaction، تب‌ها، screenshot و statusهای Tool توسعه یافته‌اند؛ موارد باقی‌ماندهٔ واقعی در Bugsbunny آمده‌اند.
- **راهنمای Agentها:** محدودیت روزانهٔ CI حذف شده و تغییرات کوچک مستنداتی/کم‌ریسک نباید منتظر Actions بمانند.

این بازبینی بر اساس سورس و تاریخچهٔ ۳۰۹ کامیت انجام شده است؛ تست محلی اجرا نشده. Workflow `Windows Desktop Installer` برای HEAD فعلی در زمان بازبینی در حال اجرا بود؛ بنابراین Pass بودن CI یا پذیرش Windows ادعا نمی‌شود.

## وضعیت‌ها

`[ ]` باز · `[~]` نیازمند پیاده‌سازی/بررسی/تست ایجنت · `[a]` بررسی و تست ایجنت کامل، فقط پذیرش مالک باقی · `[x]` تست مرتبط اجرا و معیار پذیرش تکمیل شده

## P0 — دامنهٔ محصول و پایداری

- [~] **BRAND-001 — تثبیت هویت نمایشی Avan (AOne) و تم سفید-طلایی.** نام، تلفظ، لوگو/آیکون، پرتره‌های Light/Dark، عنوان پنجره، Installer، Updater و متن‌های فارسی/انگلیسی باید یکدست باشند. شناسه‌های داخلی و مسیر داده فقط برای سازگاری حفظ شوند؛ در UI نام Kira/A1 قدیمی باقی نماند.
- [~] **OPT-095 — یکپارچه‌سازی دامنهٔ محصول Avan.** فقط هویت Avan؛ Ren/Mika، Kira Code/Kode، IDE/Workspace کدنویسی، شخصیت زنده/متحرک، Live2D/VRM، مدل 2D/3D، رقص، حرکت، ایموت، Mood Card و نور/هاله/Orb شناور خارج از محصول باشند. Memory و Emotion داخلی، Chat، Voice، Vision، Desktop و Self-Inspection فقط‌خواندنی حفظ شوند. داده‌ها و گفتگوهای قدیمی حذف نشوند. باقی‌مانده: ممیزی کامل کد/دارایی/Import/Installer و حذف هر مسیر فعال باقی‌مانده.
- [~] **BUG-044 — Self-Observation و چرخهٔ عمر Host/Bootstrap.** لغو، Cache، Worker join، Shutdown و شواهد Latency باید قابل‌اتکا باشند. پذیرش نصب‌شدهٔ Windows، سخت‌افزار صوتی و Restart/Shutdown باقی است؛ جزئیات در [Bugsbunny](Bugsbunny.md).
- [~] **CI-001 — Emotion Persistence Boundary lockfile.** همگامسازی فقط ورودیهای مفقود `vigem-client` در `ui/src-tauri/Cargo.lock`، بدون ارتقای crateهای دیگر؛ معیار پذیرش: `cargo metadata --manifest-path ui/src-tauri/Cargo.toml --locked` موفق شود.
- [ ] **OPT-040 — بازبینی مستقل معماری.** ارزیابی مستقل معماری و ثبت فقط ریسک‌های واقعی باز؛ خودارزیابی مجری برای تأیید نهایی کافی نیست.

## P1 — Chat، Desktop و Vision

- [~] **BUG-095 / OPT-093 — Desktop Agent و Computer Use.** کشف برنامه، رفع ابهام، Approval، اجرای `desktop_task`، خواندن صفحه پیش از عمل، انتخاب کوتاه‌ترین مسیر، rate-limit handling و بررسی نتیجه پیاده‌سازی شده‌اند. دسترسی مستمر بین Restartها ذخیره می‌شود؛ Kill Switch آن را پاک می‌کند و عملیات حساس همچنان Approval می‌خواهند. تست‌های واقعی Windows برای App discovery، Gamepad، Approval، persisted grant و اثبات اثر باقی است.
- [~] **OPT-094 — یکپارچگی Desktop input و cancellation.** InputLease مشترک برای Chat/Live/desktop_task، لغو Tool با نشست مالک و privacy policy واحد حفظ شود. تست concurrency، cancellation و Kill Switch روی Windows باقی است.
- [~] **OPT-087 — اولویت ابزار ساختاریافته.** Observation تازه پیش از input، UIA/ابزار ساختاریافته پیش از مختصات، بررسی اثر پس از هر عمل و واگذاری به Computer Use فقط در صورت نیاز. رفتار واقعی Chat/Live روی Windows تأیید شود.
- [ ] **OPT-055/056/057/061/072 — کنترل اشاره‌گر و Fast Path.** کلیک بدون جابه‌جایی Pointer در صورت امکان UIA، محافظ takeover، Fast Path دوزبانه و Pointer محدود/قابل‌لغو را به‌عنوان یک Workstream نگه دارید؛ تست تعاملی و بنچمارک Windows باقی است.
- [~] **OPT-066/067/073 — Grounding و مختصات دسکتاپ.** اتصال مختصات به فریم/پنجرهٔ تازه، DPI/monitor transform و بررسی اثر پس از عمل را یکپارچه تکمیل کنید. OPT-062 و OPT-084 طبق وضعیت ثبت‌شدهٔ مالک تکمیل‌شده‌اند و از صف فعال حذف شده‌اند؛ Runtime یا Event Bus موازی نسازید.
- [~] **BUG-109/110/111/119/122 — Eye، Screenshot و Chat continuity.** کد مسیر Consent/Readiness، تشخیص شکست Live، Frame freshness، Screenshot attachment، Conversation-scoped cache، Vision-capability routing و terminal-state UI توسعه یافته است. تست‌های مرتبط روی HEAD فعلی و پذیرش Windows هنوز لازم‌اند؛ جزئیات در [Bugsbunny](Bugsbunny.md).

## P1 — Provider، Memory و امنیت

- [~] **OPT-090/091 — Model catalogue و routing.** Free-model auto-enable و مدل/اولویت انتخاب‌شده در Chat پیاده‌سازی شده‌اند. باقی‌مانده: اتصال ProjectCatalog و Gateway، eligibility/capability، اولویت Key/Model، cooldown و fallback قطعی. مشکل ارسال Effort از این Workstream جدا و در BUG-126 پیگیری می‌شود؛ هیچ مدل یا سهمیه‌ای را بدون شواهد زنده تضمین نکنید.
- [ ] **OPT-068 — Keys UI و بازیابی تنظیمات Provider.** مدیریت کلیدها باید ساده، امن و مبتنی بر قرارداد typed باشد؛ وضعیت ذخیره‌شده و خطاهای واقعی روی Windows تأیید شوند.
- [~] **OPT-085 — تکمیل Memory عامل‌محور Avan.** حافظهٔ گزینشی و مشترک بین گفتگوهای همان شخصیت؛ Facts/Moments/Summaries/Habits/Voice Samples همراه Evidence، provenance، timestamp، confidence، expiry، correction و Forget؛ خلاصه‌سازی bounded و backfill انتخابی؛ اتصال رویدادهای مهم Vision/Game به حافظه بدون ذخیرهٔ فریم یا transcript کامل؛ جداسازی کامل دادهٔ شخصیت‌ها. بازیابی معنایی باید واقعاً در مسیر Chat/Live فعال باشد و retrieval با هزینهٔ مستقل از اندازهٔ کل حافظه، محدودیت توکن و deadline اجرا شود. موارد پیاده‌سازی/پذیرش در BUG-120 و BUG-128 پیگیری شوند. — پیشرفت (Claude، 2026-12-28): یادداشت کوتاه هر بازی با `aone_remember(game)` در همان حافظه (قابل ویرایش/حذف) و یادآوری آن در Live از روی عنوان پنجره؛ Event/Moment ساختاریافته هنوز باز است.
- [ ] **OPT-086 — سطح ریسک ابزارها و دادهٔ غیرقابل‌اعتماد.** ابزارها بر اساس read-only/reversible/irreversible طبقه‌بندی شوند؛ ورودی/خروجی خارجی tainted بماند و عملیات حساس Approval صریح بخواهد.
- [~] **BUG-094 — Credential Vault و Google key slots.** مهاجرت، چند Slot، failover و Backup/Restore روی پروفایل واقعی Windows تأیید شوند.

## P2 — Voice و رفتار Chat

- [~] **OPT-059 — Gemini Live warm-start و پایداری نشست.** مدل اصلی/fallback، startup budget، شروع بدون دستگاه صوتی، لغو startup، تشخیص قطع Transport، ثبت علت و بازیابی نشست روی Windows واقعی بررسی و p50/p95 ثبت شوند.
- [~] **OPT-060 — کیفیت ASR فارسی/انگلیسی.** مکث، resume، نویز ثابت، early cutoff و عدم اجرای Tool توسط draft روی Windows واقعی اندازه‌گیری شوند.
- [ ] **OPT-053 — بنچمارک Fast Path.** p50/p95/p99 فرمان‌های محلی در برابر round-trip مدل، با ثبت شکست/لغو و شرایط یکسان، اندازه‌گیری شود.
- [~] **BUG-096 — پذیرش UI برای Chat compaction.** busy state، پایان موفق/شکست و ماندگاری checkpoint پس از restart روی Windows بررسی شود.
- [~] **BUG-121/126/127 — خطای Provider، Effort و typecheck پوسته.** علت 400 با trace واقعی تعیین شود؛ Effort در درخواست واقعی مدل اثبات شود؛ خطاهای TypeScript مربوط به Theme Picker رفع و Workflow Installer دوباره بررسی شود.
- [~] **BUG-123/124/125 — تب‌ها، عنوان گفتگو و latency evidence.** تعویض تب و stream، عنوان‌گذاری معنایی بدون API call اضافه، و Trace واقعی تأخیر/بسته‌شدن درخواست تکمیل شوند.
- [~] **BUG-112 — Updater graceful shutdown.** Close to Tray، انتظار خروج، رد/تأیید Force Close و لغو امن Update روی نصب واقعی Windows تأیید شود.

## قواعد بستن

- وضعیت را فقط با تست واقعاً اجراشده و شواهد همان HEAD تغییر دهید.
- `LOCAL_TESTER.md` فقط مراحل پذیرش مالک روی Windows را نگه می‌دارد؛ وضعیت رسمی در همین Tracker یا Bugsbunny است.
- موارد تکمیل‌شده OPT-062 و OPT-084 از صف فعال حذف شده‌اند؛ Piper نیز به‌دلیل تصمیم مالک از دامنهٔ محصول حذف شده و نباید به‌عنوان کار باقی‌مانده برگردد.
- باگ‌های محصول در [Bugsbunny.md](Bugsbunny.md) نگه‌داری می‌شوند؛ شرح تکراری در Tracker ننویسید.
- CI سهمیهٔ روزانهٔ اجباری ندارد. برای تغییر کوچک مستنداتی/کم‌ریسک Actions را دستی اجرا نکنید؛ ابتدا بررسی محلی متناسب انجام دهید. نبود CI به معنی Pass نیست.

## Line-by-line code review (owner request 2026-12-25)

Reviewed files are listed here so no agent re-reads them.

- [x] `rust/aone_host/src/chat/worker.rs` (Claude)
- [x] `rust/aone_host/src/chat.rs` (Claude)
- [x] `rust/kira_host/src/{computer_agent,gamepad_tool,desktop}.rs`, `chat/approval.rs` (Claude)
- [x] `rust/kira_host/src/{live_tool_port,screenshot_tool,vision_live}.rs`; all of `chat_tools.rs` non-test code (Claude)
- [x] `rust/aone_voice_live_bridge/src/transport.rs` lines 200-1180 (Claude)
- [x] `rust/kira_host/src/voice_live.rs` (Claude)
- [x] `rust/memory_engine` (lifecycle, index, ingest, retrieve, prompt, store, vectors, extract; schema/ skimmed only), `aone_app/src/memory_emotion/{memory,observation,backfill}.rs`, `kira_host/src/chat/memory.rs` (Claude)
- [x] `chat/{attachments,commands,desktop_alias}.rs`, `settings.rs`; `settings_runtime.rs` lines 1-1040 only (Claude)
- [x] `settings_runtime.rs` up to line 1300 (tests not reviewed); `aone_providers/src/{common,gemini,openai,anthropic}.rs` (Claude)
- [ ] Note: `settings.import` can never succeed for changed keys (no grant path); no UI uses it today
- [x] Conversation summaries wired: after each completed chat turn, the oldest 30 aged-out messages are folded into Memory (`summary_cursor` is a message id) (Claude)
- [x] `rust/kira_voice_live_bridge` (`lib.rs`, `transport.rs` non-test code); fixed long Live replies skipping words (playback queue held only 2.4s) (Claude)
- [x] `rust/kira_app/src/voice.rs` non-test code; fixed false "no session" error when closing voice (Claude)
- [x] `kira_providers/src/{connection_test,credential,usage,model_catalog,computer_use}.rs` (Claude)
- [x] `kira_host/src/providers.rs`, `settings_runtime.rs` (complete) (Claude)
- [x] `aone_vision` (all); `aone_desktop` except `windows.rs`, `windows_raw.rs`, `capabilities.rs`, `fake.rs` (Claude)
- [x] `kira_desktop/src/{windows,windows_raw}.rs` (backend paths; app discovery section skimmed) (Claude)
- [x] `ui/src/chat/{ChatWorkspace,message-list}.jsx`, stream-buffer, tool-progress, screenshot-delivery (markup section skimmed) (Claude)
- [x] `ui/src-tauri/src/main.rs`; fixed close-to-tray using an outdated cached setting (fixed request id) and a duplicate-request race (Claude)
- [x] `rust/aone_chat` (all non-test code); no immediate retry on quota errors (Claude)
- [x] `aone_voice_runtime` (`local`, `vad`, `tts`, `turn`, `buffer`, parts of `asr`/`dsp`): barge-in no longer drops the start of the sentence; failed playback no longer leaves a request open; noise smoothing fixed. `devices`, `tts_wav`, `piper_host`, `audio`, `routing`, `diagnostics` not reviewed yet (Claude)
- [x] `kira_host/src/bootstrap.rs` (no bug found) (Claude)
- [x] `ui/src/pages/{VoicePage (logic; markup skimmed),VoiceControlPage,MemoriesPage,SettingsPage,GalleryPage}.jsx`, `voice-chat-submit.js`, `App.jsx`, `bridge/`, `components/`, `tooltips.js` (Claude)
- aone_voice_runtime: devices, tts_wav, audio, routing, diagnostics reviewed. Piper backend and UI option were subsequently removed per owner decision; do not reopen Piper-specific work.
- emotional_engine (part 1): classifier, emotion_parser, emotion_prompt, behavior, relationship reviewed. Fixed: negation matched inside words ("خونه" -> "نه"); "اتوبوس" read as flirt; "خستم" missed; a "[1, 2]" first line deleted from replies.
- Owner request 2026-12-26: Piper removed (backend, install script, UI option). Offline voice keeps ASR; spoken replies need Gemini Cloud TTS. Stored "piper" settings map to cloud_wav; settings schema unchanged.
- emotional_engine (part 2): memory, learning, persistence reviewed; no change needed. Review fixes (not removals) were ported to `main` 2026-12-27.
- emotional_engine (part 3): engine core, transitions, behavior/prompt policy, character state, snapshot, self-model reviewed. Fixed: the self-model evidence ledger (128) filled up after repeated tool use and then rejected every later tool observation.
- emotional_engine (part 4) + checkpoint store: self_awareness, aggregate snapshot, restore reviewed. Fixed: the emotion SQLite journal kept 4096 full copies of the state (never read), bloating the file checked on every turn (now 64, old stores compacted once); each save validated the aggregate twice.
- `aone_app`: memory_emotion (emotion, recovery), memory_embedding, brain_state_store, brain_runtime reviewed. Fixed: every Brain state change left a new backup file that was never removed (now the newest 8 are kept). Fixed: Emotion startup failed when the PC clock was behind the last checkpoint. 
- `brain.rs`, `brain/*`, `aone_host/src/brain_reflection.rs` reviewed. Fixed: "اسمت رو یادمه" was treated as a wrong user name and injected a correction note into the next prompt.
- `aone_host/src/capture.rs` (no change) and `device.rs` reviewed. Fixed: the screen error console hid the word "Bearer" but not the token after it.
- `aone_host/src/sqlite_store.rs` + `sqlite_store/*` reviewed. Fixed: saving one chat message was 3 separate disk commits; now one transaction.
- `aone_host/src/settings_runtime.rs` + `settings_runtime/repository.rs` reviewed. Fixed: after returning to an earlier settings state, recovery of a corrupt file could restore an older backup instead of the previous one.
- `aone_host/src/vision_runtime.rs` reviewed. Fixed: with Eye Mode off, every chat turn still carried the full live-vision rules and runtime snapshot.
- `aone_host/src/voice_tts.rs` reviewed. Fixed: Cloud TTS token rejected with HTTP 401 is now invalidated instead of remaining cached.
- `aone_host/src/model_commands.rs`, `history.rs` (no change) and `voice_tts.rs` reviewed. Fixed: a Cloud TTS token rejected with HTTP 401 stayed cached for up to 45 minutes.
- New `desktop_analyze` (commit 07f27535) reviewed. Fixed: it had no overall time limit, retried a missing model with every key, and gave up on an empty answer without trying the next model.
- UI reviewed: `chat/*` (except ChatWorkspace/message-list, done earlier), `memory/memory-client.js`, font/theme/persona pickers, `main.jsx`, `mobile.js`, `free-models.js`, `platform/*`. Fixed: closing the rename box unchanged saved the placeholder as the title; removed dead code in `display-text.js`. The mood string stays at display frame rate (owner: smoothness first). Left: `performance/`, `navigation/`, `glass/`, CSS files.
- UI reviewed: `performance/`, `navigation/`, `glass/`, the chat code blocks and Errors "Copy all" change (bb6d0d39); no fix needed. `pages/PreviewPage.jsx` has no importer (left in place). CSS was only checked for endless animations, not line by line.
- `aone_host/src/{startup_health,mic_test,model_install}.rs` reviewed. Fixed: the offline voice model download failed whenever the server took more than 0.5 s to answer (the poll slice was also the header read timeout).
- External review (2026-12-27) checked: the planner offers only the Google route on purpose (see `bootstrap.rs`), and the UI has no screen for adding providers; opening other routes is an owner decision. The two layer exceptions stay under OPT-022/OPT-023.
- `aone_host/src/{main,lib,dispatch_watch,skills,voice,emotion,memory,memory_tool,identity,diagnostics,credential_vault,external_diagnostics,telemetry_file,crash_evidence_file}.rs` reviewed. Fixed: a damaged diagnostics log (crash mid-write, older record shape) stopped the desktop app from starting, and a full log stopped logging for good; on Windows the ASR host, model self-test and Event Viewer query no longer open console windows (not compiled or checked on Windows here).
- `aone_app/src/{netguard,cancel,events,telemetry_runtime}.rs` and `aone_host/src/{provider_test,memory_observer,capability_guidance,character_profile_store,self_inspection}.rs` reviewed. Fixed: after one burst of events filled the UI queue, no further event ever reached the window (the host now resumes after the lag marker).
- `aone_app/src/{session,lib,credentials,character_profile_bootstrap,skills,skills_service,character_profiles,diagnostics,crash_evidence,device_inventory}.rs` and their submodules reviewed. Fixed: audio devices were fully re-scanned every 0.5 s for the whole app lifetime (now every 5 s; only the settings pickers read the list); the crash-evidence thread woke 40 times a second while idle. Noted: `skills_service.rs` has no caller and enabled skills are never added to a prompt (no skills screen in the UI either); left as is, owner decision.
- `aone_app/src/settings/{service,validation,migration}.rs`, `secret_migration.rs`, `secret_backup.rs` reviewed; no change needed.
- `aone_ipc` and `aone_sqlite` reviewed. Fixed: online backups copied 16 pages per 10 ms pause, so every 16th emotion save added ~100-140 ms before the reply (now ~10-18 ms).
