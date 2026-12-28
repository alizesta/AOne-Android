# Bugsbunny — Active Defect Ledger

این فایل فقط باگ‌های حل‌نشده یا نیازمند تست/پذیرش واقعی را نگه می‌دارد. گزارش‌های حل‌شده و تاریخچهٔ CI در این دفتر جایی ندارند.

**آخرین بازبینی:** 2026-12-28  
**HEAD سورس مبنا:** `b8ef460350425a49a6fd2474e07ce46633febd17`  
**دامنهٔ بررسی:** ۳۰۹ کامیت پس از `3e034073e5f5275a32d15e1847e7147184ebe53d`

تغییرات سورس و تست‌های اضافه‌شده بررسی شده‌اند؛ در این بازبینی هیچ تستی اجرا نشده و Pass بودن CI/Windows تأیید نشده است.

## خلاصهٔ فعال

| شناسه | شدت | وضعیت | موضوع |
|---|---|---|---|
| BUG-044 | Critical | [~] | Self-Observation و چرخهٔ عمر Host/Bootstrap |
| BUG-095 | Major | [~] | Desktop Agent، App discovery و دسترسی مستمر |
| BUG-109 | Major | [~] | Consent و ترتیب شروع Voice/Gemini Live/Eye |
| BUG-110 | Major | [~] | وضعیت واقعی Eye، تحویل end-to-end فریم و بازیابی Live |
| BUG-111 | Major | [~] | Screenshot attachment در UI Bridge |
| BUG-112 | Moderate | [~] | خروج امن Kira هنگام Update |
| BUG-119 | Critical | [~] | نابینایی Live با وجود Eye فعال، Vision routing و Tool terminal state |
| BUG-120 | Major | [~] | حافظهٔ بلندمدت گزینشی و بازیابی بین گفتگوها |
| BUG-128 | Major | [~] | بازیابی ترکیبی Memory، مقیاس‌پذیری و بودجهٔ زمانی مسیر Chat |
| BUG-121 | Major | [~] | خطای Gemini 400 INVALID_ARGUMENT در پیام‌های مربوط به نام |
| BUG-122 | Moderate | [~] | نشانگر دائمی وضعیت Real-time Vision در Island |
| BUG-123 | Major | [~] | امکان تعویض تب هنگام تولید پاسخ |
| BUG-124 | Major | [~] | تولید و به‌روزرسانی خودکار عنوان تب بر اساس موضوع گفتگو |
| BUG-125 | Major | [~] | تأخیر پاسخ، خطای بسته‌شدن درخواست و توضیح فنی بدون شواهد |
| BUG-126 | Major | [~] | اعمال Effort در درخواست واقعی Provider و همهٔ مسیرهای Route |
| BUG-127 | Major | [~] | خطاهای TypeScript در Theme Picker و توقف Windows Installer |
| BUG-129 | Major | [ ] | Android UI: نظم بصری، چیدمان Header و جایگاه تب Chat |
| BUG-130 | Moderate | [ ] | Android Settings/Appearance: زبان، فونت و تب‌های Memory/Voice |
| BUG-131 | Major | [ ] | Android navigation: سوایپ منوها و جابه‌جایی تب/گفتگو |
| BUG-132 | Major | [ ] | Android UI: ناپدیدشدن تب‌ها هنگام بازشدن کیبورد |
| BUG-133 | Major | [ ] | Android Chat: پرش و ناپایداری اسکرول و دنبال‌کردن انتهای گفتگو |
| BUG-134 | Major | [ ] | Android Chat composer: جای فیلد، Effort و انتخاب مدل |
| BUG-135 | Major | [ ] | Android Voice input: میکروفن و تبدیل گفتار به متن |
| BUG-136 | Major | [ ] | Android Island Mode |
| BUG-137 | Major | [ ] | Android Live Vision |
| BUG-138 | Major | [ ] | همگام‌سازی نسخه Android با upstream آوان (AOne) |
| BUG-139 | Critical | [ ] | Android APK: نصب نسخه جدید روی قبلی بدون Package/Signature error |

## BUG-044 — Self-Observation و چرخهٔ عمر Host/Bootstrap

**ریشه/اثر:** لغو درخواست، Cache و چرخهٔ عمر Worker باید هماهنگ باشند. Worker رهاشده یا Shutdown ناقص می‌تواند پاسخ دیررس، شواهد نامعتبر یا ناپایداری Host ایجاد کند.

**باقی‌مانده:** تست‌های regression روی HEAD فعلی و پذیرش نصب‌شدهٔ Windows برای سخت‌افزار صوتی، Restart/Shutdown و رفتار واقعی سرویس‌ها. آمار p50/p95/p99 فقط با تعداد نمونه و روش اندازه‌گیری ثبت‌شده پذیرفته است.

**معیار بستن:** cancellation در تمام مرزها رعایت شود؛ shutdown Workerها را جمع کند؛ تست regression و پذیرش واقعی Windows نتیجهٔ مستند داشته باشند.

## BUG-095 — Desktop Agent و ابزارهای Chat/Live

**تغییرات سورس:** `desktop_task` چرخهٔ Look → Act → Look دارد؛ پیش از اولین عمل کل صفحه را می‌خواند، کوتاه‌ترین مسیر را انتخاب می‌کند، درخواست‌های مبهم یا دارای هزینهٔ ناخواسته را متوقف می‌کند و پس از هر مرحله نتیجه را بررسی می‌کند. سقف فعلی ۶۰ مرحله و ۱۰ دقیقه است. Live می‌تواند ابزارهای مستقیم Desktop را استفاده کند و در صورت ناتوانی، کل هدف را به `desktop_task` واگذار کند. مدل‌های Computer Use به‌ترتیب Flash-Lite، Flash، Helium و Argon امتحان می‌شوند.

دسترسی مستمر Owner در فایل دادهٔ برنامه نگه‌داری می‌شود و پس از Restart باقی می‌ماند. Kill Switch فایل Grant را حذف می‌کند. حذف، بستن و ارسال همچنان Approval جدا می‌خواهند.

**باقی‌مانده:** تست Windows برای کشف نام برنامه، ابهام/هدف stale، Deny/Approve، تأیید Process/Window پس از Launch، Gamepad، ورودی هم‌زمان، ماندگاری Grant پس از Restart و لغو آن با Kill Switch.

**معیار بستن:** Deny هیچ عملی انجام ندهد؛ ورودی مبهم fail-closed باشد؛ نتیجه با مشاهدهٔ تازه تأیید شود؛ Grant فقط در محدودهٔ مجاز عمل کند و Kill Switch آن را لغو کند.

## BUG-109 — Consent و ترتیب شروع Voice/Gemini Live/Eye

**تغییرات سورس:** مسیر شروع Eye همچنان به consent صریح، تنظیم فعال، Capture در دسترس و Voice Live آماده وابسته است. Gemini Live اکنون `gemini-4-live` را به‌عنوان مدل اصلی شروع می‌کند و در صورت شکست Handshake به `gemini-live-1` و سپس `gemini-3.8-live` می‌رود؛ fallback فقط هنگام شروع نشست است. startup budget کلی ۷۵ ثانیه است. شروع Live در نبود میکروفن یا بلندگو نباید صرفاً به‌خاطر نبود دستگاه شکست بخورد.

**باقی‌مانده:** اجرای تست‌های consent/rollback/cancellation روی HEAD و پذیرش Windows برای شروع و توقف Live/Eye، نبود دستگاه، permission و قطع شبکه.

**معیار بستن:** بدون consent هیچ capture پیوسته‌ای شروع نشود؛ Eye قبل از Ready شدن Live فعال نشود؛ شکست startup یا قطع نشست وضعیت واقعی و خطای قابل‌فهم بدهد.

## BUG-110 — وضعیت واقعی Eye/Vision و خطای Live

**تغییرات سورس:** Transport علت redacted آخرین شکست را نگه می‌دارد؛ Host نشست Live متوقف‌شده را reap می‌کند، status را از Ready خارج می‌کند و خطا را به Diagnostics می‌فرستد. Voice UI افت نشست را پایش می‌کند و علت خطا را نمایش می‌دهد. Eye با تنظیم پیش‌فرض هر ۲ ثانیه و سقف ۳۰ فریم در دقیقه کار می‌کند؛ روشن بودن Setting به‌تنهایی active بودن Eye را ثابت نمی‌کند.

**باقی‌مانده:** تست‌های stale/stalled/error، قطع Transport و restart روی HEAD فعلی؛ بررسی اینکه accepted-frame count و freshness با تصویر واقعاً رسیده به Live منطبق باشند.

**معیار بستن:** Live مرده Ready گزارش نشود؛ علت قطع تا حد امن حفظ شود؛ active فقط با فریم پذیرفته‌شده و تازه گزارش شود.

**الزام تکمیلی — ادعای دیدن تصویر باید مبتنی بر فریم واقعی باشد:**
- وقتی کاربر می‌پرسد «هنوز می‌بینی؟» یا دربارهٔ محتوای صفحه سؤال می‌کند، صرف روشن بودن Eye، Setting، Worker، یا وجود Session مجوز پاسخ «بله، تصویر را می‌بینم» نیست.
- پیش از اعلام مشاهدهٔ زنده، وضعیت همان لحظه را از Runtime بخوانید: زمان آخرین Capture موفق، شناسه/نسخهٔ فریم، نتیجهٔ FrameGate، پذیرش در صف، Session ID مقصد و نتیجهٔ واقعی ارسال روی Transport. همهٔ این شواهد باید به یک فریم و یک درخواست/Session قابل‌هم‌بستگی باشند.
- تفکیک کنید: captured، admitted/queued، transport-write-succeeded و provider-acknowledged. فقط مرحله‌ای را موفق اعلام کنید که شواهد همان مرحله موجود است. اگر Gemini Live رسید دریافت فریم را ارائه نمی‌کند، ادعای «Gemini قطعاً فریم را دریافت کرده» ممنوع است؛ محدودیت تأیید را صریح بیان کنید.
- اگر فریم تازه، مسیر ارسال معتبر یا تطابق Session قابل اثبات نیست، Kira باید بگوید در حال حاضر نمی‌تواند دیدن زنده را تأیید کند؛ نباید از متن چت، وضعیت toggle یا شمارندهٔ محلی نتیجه بگیرد که تصویر را می‌بیند.
- پاسخ دربارهٔ وضعیت Vision باید از snapshot معتبر Runtime و timestamp آن مشتق شود، نه از ادعای خود مدل. دادهٔ قدیمی باید stale محسوب شود و سن فریم با threshold مشخص سنجیده شود.
- تست کنید که پس از توقف Capture، قطع WebSocket، بسته‌شدن/تعویض Session، خطای Provider و stale شدن فریم، Kira دیگر «می‌بینم» نگوید؛ پس از دریافت فریم تازه و ارسال موفق نیز وضعیت درست بازیابی شود.
- هیچ logی نباید payload تصویر، کلید یا محتوای خصوصی صفحه را ذخیره کند؛ شناسه‌ها، timestampها و نتیجهٔ مرحله کافی‌اند.

**افزوده برای بررسی Claude — تحویل واقعی و Recovery:**
- در مسیر فعلی، `send_live_video_frame` از App به `send_video_frame` Bridge می‌رسد و `queue_video` فریم را ابتدا در صف/حافظهٔ محلی قرار می‌دهد. افزایش `frames_sent_this_run` ممکن است فقط پذیرش محلی را نشان دهد، نه نوشتن موفق پیام تصویر روی WebSocket یا دریافت آن توسط Gemini. این فرضیه باید با کد حلقهٔ `run_one_session`، نتیجهٔ WebSocket send و Session فعال تأیید یا رد شود.
- `worker_running=true` به‌تنهایی اثبات گردش واقعی Worker نیست. وضعیت باید capture freshness، gate admission، queue، transport و Live session را جدا نشان دهد.
- شمارنده‌ها و زمان‌های `captured`، `admitted/queued` و `websocket_write_succeeded` جدا شوند. فقط با تأیید همان مرحله از واژهٔ sent/delivered استفاده شود؛ اگر Provider رسید دریافت فریم را expose نمی‌کند، این محدودیت روشن بماند.
- Telemetry برای Capture failure، FrameGate drop، queue replacement/drop، transport unavailable، socket write failure، session close/reconnect و stale frame با correlation/session ID اضافه/بررسی شود؛ payload تصویر و اطلاعات محرمانه log نشوند.
- قطع Transport، server close، websocket send rejection، session replacement، pause/resume، unchanged-frame heartbeat، cancellation و network recovery روی Windows تست شوند.
- بازیابی نشست مرده باید خودکار و بدون خاموش/روشن‌کردن دستی Eye یا Voice باشد؛ queue/cache متعلق به Session قدیمی پاک شود، reconnect با backoff محدود انجام شود و دو Worker/Session هم‌زمان ساخته نشوند.
- stateهای `disabled`، `starting`، `active`، `stalled`، `reconnecting` و `error` از هم تفکیک شوند؛ enabled یا worker spawned معادل active نیست.

## BUG-111 — Screenshot attachment در قرارداد UI Bridge

**ریشه/اثر:** Screenshot باید از مسیر typed/versioned به Conversation هدف برسد و از transcript یا scope اشتباه نشت نکند.

**باقی‌مانده:** parity بین Schema، Generated TypeScript، Rust producer و UI listener؛ تست end-to-end اندازه/یک‌باره بودن Capture، ارسال به Conversation صحیح و رفتار Route بدون Vision.

**معیار بستن:** Screenshot دقیقاً به Conversation هدف برسد؛ payload تصویر به Route متنی ارسال نشود؛ شکست/رد Capture به‌درستی گزارش شود.

## BUG-112 — Updater graceful shutdown

**ریشه/اثر:** Update باید منتظر خروج واقعی process باشد؛ Close to Tray نباید به‌اشتباه خروج تلقی شود. رد Force Close باید Update را لغو کند و Kira را باز بگذارد.

**باقی‌مانده:** اجرای نصب‌شدهٔ Windows با Close to Tray روشن/خاموش، خروج process tree، رد Force Close و تأیید Force Close.

**معیار بستن:** هیچ فایل در حال استفاده‌ای هنگام Update جایگزین نشود؛ رد Force Close به توقف Update منجر شود؛ ادامه فقط پس از خروج واقعی انجام شود.

## BUG-119 — پیوستگی Eye → Chat و وضعیت Tool

**تغییرات سورس:** Chat می‌تواند فریم پذیرفته‌شدهٔ Eye را از Tool فقط‌خواندنی بخواند؛ Screenshot قبلی بدون Capture مجدد و فقط در همان Conversation قابل‌استفاده است؛ cache با Privacy denial پاک می‌شود؛ Gateway تصویر را بر اساس capability واقعی Vision route می‌کند؛ UI تا terminal event معتبر busy/activity را آزاد نمی‌کند. برای اشاره به نقطه‌ای از تصویر تمام‌صفحه، marker داخلی `[[at:X,Y]]` از متن نمایش‌داده‌شده حذف می‌شود و Reply Island کنار نقطه قرار می‌گیرد.

**باقی‌مانده:** اجرای تست‌های Rust/Host/UI روی HEAD فعلی و پذیرش Windows برای Eye تازه، سؤال پیگیری، Conversation دیگر، Route متنی، لغو درخواست و جای‌گذاری Island در DPI/چندمانیتور.

**معیار بستن:** فریم stale یا متعلق به Conversation دیگر استفاده نشود؛ Route متنی image bytes نگیرد؛ هر درخواست دقیقاً یک terminal event داشته باشد؛ marker داخلی هرگز به کاربر نمایش داده نشود.

**الزام تکمیلی — پاسخ دیداری باید به فریم همین لحظه متصل باشد:**
- ادعای «صفحه/چت جلوی چشمم است» فقط وقتی مجاز است که فریم تازه‌ای از Capture واقعی همین دستگاه/درخواست وجود داشته و زنجیرهٔ انتقال آن تا Session فعال Gemini Live با شواهد مرحله‌ای قابل ردیابی باشد.
- برای هر پاسخ مبتنی بر Vision، در صورت امکان یک metadata داخلی و غیرقابل‌دستکاری به context مدل متصل کنید که شامل capture timestamp، frame ID، freshness، session ID، و آخرین مرحلهٔ تأییدشدهٔ transport باشد. این metadata نباید توسط متن کاربر یا خروجی مدل قابل جعل باشد.
- اگر پاسخ بر اساس Screenshot ذخیره‌شده یا attachment است، آن را «تصویر پیوست‌شده/آخرین تصویر» توصیف کند، نه «دیدن زنده». زمان و Conversation مالک فریم باید رعایت شود.
- مدل نباید صرفاً با مشاهدهٔ عبارت «Eye Vision connected/active» یا پیام قبلی خودش، دسترسی دیداری را نتیجه بگیرد. وضعیت اتصال، دسترسی به فریم، و دریافت فریم توسط مدل سه گزارهٔ مستقل‌اند.
- تست پذیرش باید یک محتوای دیداری تصادفی/تازه روی صفحه قرار دهد و از Kira دربارهٔ همان محتوا سؤال کند؛ سپس Capture را متوقف، تصویر را عوض و Session را قطع/تعویض کنید. پاسخ باید فقط وقتی با محتوای تازه تطابق داشته باشد که مسیر فریم جدید واقعاً موفق شده باشد؛ در غیر این صورت عدم دسترسی را صادقانه اعلام کند.
- تست‌ها باید false-positive را هم پوشش دهند: Worker زنده ولی Capture متوقف، فریم در صف ولی ارسال‌نشده، ارسال موفق به Session قدیمی، فریم stale، Screenshot متعلق به Conversation دیگر و Provider فاقد قابلیت Vision.

**افزوده برای بررسی Claude — رفتار نابینایی Live:**
- رفتار گزارش‌شده: Eye Mode و Runtime گاهی `active`، `worker_running=true` و شمارندهٔ فریم افزایشی نشان می‌دهند، اما Gemini Live در مکالمه می‌گوید تصویر را نمی‌بیند. این علامت هنوز علت دقیق را مشخص نمی‌کند: Capture، FrameGate/Orchestrator، صف Bridge، Session اشتباه، مدل فاقد ورودی تصویر یا WebSocket send ممکن است درگیر باشند.
- یک فریم را با شناسهٔ یکتا از Capture تا FrameGate، `VisionService.submit`، Orchestrator، `queue_video`، `run_one_session`، ساخت پیام `realtimeInput.video` و WebSocket send دنبال کنید؛ Session ID و زمان هر مرز ثبت شود.
- مدل Live فعال، Session دریافت‌کننده، پشتیبانی مدل از تصویر، MIME، ابعاد، encoding/base64 و اعتبار payload واقعی بررسی شوند. دادهٔ تصویر یا کلیدها در log چاپ نشوند.
- پاسخ مدل به یک محتوای دیداری واضح روی صفحه در Session فعلی، Session تازه پس از reconnect، پس از چند دقیقه و پس از تغییر صفحه آزمایش شود. «نمی‌بینم» باید با correlation ID و آخرین مرحلهٔ موفق قابل ردیابی باشد.
- Screenshot tool و Eye Live جداگانه تست شوند؛ موفقیت یکی، سلامت دیگری را ثابت نمی‌کند. خطای `HTTP 400 / INVALID_ARGUMENT` در ابزار screen نیز باید با payload و خطای خام redacted جداگانه بررسی شود.


## BUG-120 — حافظهٔ بلندمدت گزینشی و بازیابی بین گفتگوهای Avan

**هدف محصول:** حافظهٔ Kira باید بین گفتگوهای مختلف همان شخصیت مشترک باشد، اما به معنی ذخیرهٔ متن کامل همهٔ گفتگوها نیست. تاریخچهٔ کامل در مالک Chat و دیتابیس Chat باقی می‌ماند؛ Memory فقط اطلاعات ماندگار و گزینش‌شده را نگه می‌دارد: هویت و ترجیحات پایدار، علایق و محدودیت‌ها، اهداف و تصمیم‌های مهم، رویدادها و وعده‌های زمان‌دار، و خلاصهٔ فشردهٔ موضوعات واقعاً مهم. احوال‌پرسی، تکرار، small talk و جزئیات گذرا نباید به‌عنوان خاطرهٔ پایدار ثبت شوند.

**وضعیت کد و تغییرات اخیر (بازبینی ایستای سورس 2026-12-28):** مخزن Memory با `character_id` scope می‌شود و Store پایدار SQLite دارد؛ Conversation ID نباید مرز حافظهٔ بلندمدت باشد. پیام‌های commit‌شده از طریق `ObservingStore` به Worker صف‌شده فرستاده می‌شوند و استخراج خودکار فعلی در `memory_engine::ingest::observe_message` عمدتاً rule-based است؛ مسیر ورود Fact پیشنهادی مدل نیز وجود دارد، اما اتصال خودکار آن به چرخهٔ عادی Chat در این بازبینی اثبات نشد. خلاصه‌سازی پس از تکمیل turn در مسیر Chat سیم‌کشی شده و cursor پیام‌محور دارد؛ backfill تاریخچهٔ قبلی همچنان از صفحهٔ Memories و به‌صورت دستی، bounded و watermark-based انجام می‌شود. بازیابی hybrid در موتور پیاده‌سازی شده، اما مسیر اصلی `prompt::build_block` آن را با `query_vector=None` فراخوانی می‌کند؛ بنابراین فعال بودن semantic embedding در مسیر اصلی Chat اثبات نشده است. همین تابع ابتدا تا ۱۰هزار Fact و در مسیر query تا ۱۰هزار Summary می‌خواند؛ این full-scan با هدف retrieval مستقل از اندازهٔ کل حافظه تعارض دارد. این یافته‌ها از خواندن سورس‌اند؛ تست یا benchmark اجرا نشده است.

در Commitهای `670b67a8d03ac4cf6fd63b64d464cf63ae079c50` و `5e05594994e7165bfdf1237c51d390b306400d99` خواندن Memory پیش از ساخت Prompt با `flush_observations()` همگام شده و چند الگوی نام فارسی به استخراج اضافه شده‌اند؛ تست‌های regression نیز اضافه شده‌اند، اما اجرا نشده‌اند و Pass بودنشان تأیید نشده است.

**باقی‌مانده:**
- اثبات end-to-end اینکه یک fact مهمِ گفته‌شده در Conversation A، پس از commit و حتی restart، در Conversation B همان شخصیت قابل بازیابی است؛ بدون وابستگی به transcript یا Conversation ID قبلی.
- بررسی اینکه `ObservingStore::append/append_turn` واقعاً برای پیام‌های کاربر به Memory متصل است؛ خطای queue، worker، extraction یا persistence نباید در مسیر Chat بی‌صدا گم شود. Telemetry باید stage، message ID، character ID، زمان و علت failure را ثبت کند، بدون ثبت متن خام یا اطلاعات حساس.
- تست ثبت نام فارسی در چند فرم («اسمم ...»، «اسم من ... است»، «نامم ...»، «من را ... صدا کن»)، بازیابی در چت تازه و عدم یادگیری از سؤال‌هایی مثل «اسمم چیه؟»، حدس، نقل‌قول یا پیام نامطمئن. اصلاح نام باید fact قبلی را کنترل‌شده supersede کند.
- قرارداد Memory Extraction ساختاریافته تعریف شود: `identity`، `preference`، `goal/decision`، `event/promise` و `summary`. فقط دادهٔ فشرده به‌همراه evidence/source IDs، timestamp، confidence، expiry و قابلیت correction/forget نگهداری شود. مدل می‌تواند candidate پیشنهاد دهد، اما schema validation، محدودیت طول، idempotency، provenance و جلوگیری از hallucination باید در Rust enforce شود.
- استخراج/خلاصه‌سازی فقط برای موارد با ارزش ماندگار یا رویداد مهم اجرا شود؛ پیام‌های عادی و transcriptها به‌صورت کامل یا خودکار به Memory کپی نشوند. Summary معنا، تصمیم‌ها و زمینهٔ لازم را نگه دارد، نه رشته‌ای از پیام‌ها را.
- اتصال واقعی `lifecycle::maintain` و `prompt::summarize` به lifecycle مناسب Chat (پایان گفتگو، threshold یا زمان‌بندی bounded) بررسی و در صورت فقدان طراحی/پیاده‌سازی شود؛ ادغام خلاصه‌ها idempotent و قابل اصلاح باشد.
- Retrieval برای هر Prompt بر اساس سؤال/موضوع انجام شود و فقط چند fact/summary مرتبط با بودجهٔ توکن محدود وارد شوند؛ حافظهٔ نامرتبط، منقضی یا متعلق به شخصیت دیگر تزریق نشود.
- Backfill تاریخچهٔ قدیمی انتخابی، bounded، resumable و idempotent باشد و از همان pipeline گزینش/خلاصه‌سازی استفاده کند. اجرای گسترده نباید تمام متن گفتگوها را به Memory منتقل کند.
- تست persistence بعد از restart، چت جدید، correction، forget، backfill، queue overflow، worker panic و isolation شخصیت اجرا شوند.

- رویدادهای مهم Vision/Game به‌صورت Event/Moment ساختاریافته (خلاصهٔ معنایی، زمان، session/game context، منبع و confidence) قابل ثبت و بازیابی باشند؛ فریم خام یا جریان پیوستهٔ تصویر به‌عنوان خاطره ذخیره نشود. تکرار رویدادها idempotent باشد و کاربر بتواند آن‌ها را اصلاح یا فراموش کند.
**معیار بستن:** اطلاعات ماندگار صریحاً اعلام‌شده در یک چت، پس از تکمیل ذخیره‌سازی در چت دیگر همان شخصیت قابل بازیابی باشد؛ فقط facts/events/summaries گزینش‌شده در Memory ذخیره شوند و متن کامل گفتگوها وارد Memory نشود؛ مکالمات عادی خاطرهٔ بی‌ارزش تولید نکنند؛ رویدادها با تاریخ/انقضا مدیریت شوند؛ اصلاح و Forget درست عمل کنند؛ retrieval محدود و مرتبط باشد؛ تمام failureهای حافظه قابل مشاهده و قابل بازیابی باشند.

- 2026-12-25 (Claude): نام کاربر در گفتگوی دیگر نمی‌ماند چون ذخیره فقط به الگوهای متنی وابسته بود. ابزار `aone_remember` (`rust/aone_host/src/memory_tool.rs`) به مدل متنی و Live اضافه شد و در همان حافظهٔ موجود می‌نویسد. نیازمند آزمون روی ویندوز.

## BUG-128 — بازیابی ترکیبی Memory، مقیاس‌پذیری و بودجهٔ زمانی مسیر Chat

**رفتار/ریسک مشاهده‌شده در بازبینی سورس 2026-12-28:** موتور Memory دارای retrieval ترکیبی متنی/برداری است، اما مسیر اصلی ساخت حافظهٔ پرامپت از `build_block` به `build_block_hybrid` با `query_vector=None` می‌رسد؛ بنابراین مسیر واقعی Chat از semantic embedding استفاده نمی‌کند، حتی اگر API بازیابی برداری در موتور موجود باشد. همچنین `memory_engine/src/prompt/build.rs` پیش از انتخاب نتایج، `store.list_facts(character_id, false, 10_000)` را اجرا می‌کند و برای Summaryها نیز تا ۱۰هزار مورد می‌خواند و سپس در حافظه رتبه‌بندی می‌کند. این الگو با هدف هزینهٔ retrieval مستقل از کل اندازهٔ حافظه ناسازگار است و در corpus بزرگ می‌تواند latency و حافظهٔ مصرفی را بالا ببرد. در همان مسیر، deadline سراسری برای ساخت context مشاهده نشد؛ مهلت 25ms مربوط به flush صف observation است و نباید به‌عنوان deadline کل retrieval تعبیر شود.

**یافته‌های تکمیلی:**
- `retrieve_hybrid` در لایهٔ Store، متن/بردار و RRF را پشتیبانی می‌کند؛ اتصال embedding باید در مسیر واقعی Chat و Gemini Live بررسی و اثبات شود، نه صرفاً در تست مستقل موتور.
- مرحلهٔ prompt building نتایج بازیابی را دوباره با فهرست کامل Factها تطبیق می‌دهد؛ API بازیابی باید رکوردهای لازم را مستقیم برگرداند تا full scan و materialization غیرضروری حذف شود.
- رتبه‌بندی Summaryها نیز باید از index/query محدود و pagination یا top-k استفاده کند؛ خواندن کل Summaryها در هر نوبت مجاز نباشد.
- مسیر بدون query و پیام‌های غیرنیازمند recall باید ارزان باقی بماند؛ identity facts پین‌شده باید با query plan محدود و index-backed انتخاب شوند.
- در `rust/aone_host/src/memory.rs` تابع `who()` در سورس بررسی‌شده فقط شناسهٔ `kira` را می‌پذیرد، در حالی که Memory Engine شناسه‌های `kira`، `ren` و `mika` را پشتیبانی می‌کند. قرارداد Host/IPC باید با دامنهٔ شخصیت‌های فعال محصول هماهنگ شود؛ اگر Ren/Mika طبق تصمیم دامنه خارج‌اند، این مسیرها نباید به‌طور تصادفی فعال شوند و باید قرارداد single-character Avan صریح و تست شود.
- در این بازبینی، `retrieve_with_embedding` و مسیرهای prompt به‌صورت ایستا بررسی شدند؛ هیچ benchmark، Build یا تست end-to-end اجرا نشده است. اعداد p50/p95/p99 و ادعای بهبود تا زمان اندازه‌گیری معتبر نیستند.

**باقی‌مانده:**
- مسیر واقعی Chat و Live را از query تا embedding، retrieval، reranking و prompt assembly trace کنید؛ ثابت کنید embedding مرتبط با همان query و model/index version استفاده می‌شود. در صورت unavailable/timeout یا mismatch، fallback قطعی به lexical retrieval اجرا شود.
- API بازیابی را به queryهای index-backed و bounded تبدیل کنید؛ به‌جای `list_facts(..., 10_000)` فقط شناسه/رکورد top-k و identity facts لازم را از SQLite دریافت کنید. Summary retrieval نیز باید محدود و index-backed باشد.
- هزینهٔ retrieval نسبت به تعداد کل خاطرات را با corpusهای ۱هزار، ۱۰هزار و ۱۰۰هزار Fact/Summary اندازه بگیرید؛ queryهای ثابت و تکرارپذیر، warm/cold cache و embedding روشن/خاموش داشته باشید. تعداد ردیف خوانده‌شده، allocations، زمان DB، زمان embedding و زمان prompt assembly جدا ثبت شوند.
- deadline و cancellation برای کل مسیر Memory context تعریف شود؛ timeout نباید Chat را متوقف کند یا worker/صف observation را حذف کند. fallback باید آخرین snapshot پایدار یا context حداقلی امن را برگرداند و علت/مرحلهٔ deferred را telemetry کند.
- سقف top-k، token budget و زمان retrieval مشخص و enforce شود؛ حافظهٔ نامرتبط، expired، uncertain نامناسب یا متعلق به شخصیت دیگر وارد prompt نشود.
- تست‌های regression برای semantic hit، lexical fallback، عدم تزریق خاطرهٔ نامرتبط، شخصیت اشتباه، index version mismatch، embedding failure، timeout/cancellation، corpus بزرگ و restart اضافه و اجرا شوند.
- `cargo test -p memory_engine` و تست‌های Host/Chat مربوط، typecheck/build لازم و benchmark روی Windows اجرا شوند؛ نتایج با commit SHA ثبت شوند.

**معیار بستن:** مسیر اصلی Chat/Live واقعاً hybrid retrieval را مصرف کند و fallback قطعی داشته باشد؛ prompt building هیچ full scan با سقف ثابت ۱۰هزار ردیفی انجام ندهد؛ هزینهٔ query با افزایش corpus متناسب با top-k/index باقی بماند؛ deadline/cancellation بدون از دست‌دادن observation کار کند؛ و تست‌های regression و benchmark روی Windows با شواهد همان HEAD موفق باشند.

---
## BUG-121 — خطای Provider با HTTP 400 / INVALID_ARGUMENT در پیام‌های مربوط به نام

**رفتار مشاهده‌شده:** هنگام گفتگوی Kira دربارهٔ نام کاربر، Provider گاهی درخواست را با `HTTP 400, INVALID_ARGUMENT` رد می‌کند. یک خطای مشابه برای ابزار `screen` نیز گزارش شده است؛ هنوز ثابت نشده هر دو از یک payload یا مسیر مشترک ناشی می‌شوند. پس از خطا، Kira توضیح حدسی دربارهٔ «فیلتر امنیتی/کلمهٔ حساس» داده است؛ این توضیح هیچ شاهد فنی ندارد و نباید علت پذیرفته شود.

**باقی‌مانده:**
- بازتولید با ورودی فارسی کوتاه دربارهٔ نام، همان ورودی در چت تازه، ورودی انگلیسی معادل و سؤال عادی غیرمرتبط؛ ثبت model/route، request correlation ID، endpoint، نوع پیام‌ها و ساختار پارامترها.
- مقایسهٔ Provider request پیش و پس از تزریق Memory block؛ بررسی system prompt، message parts، tool declarations، response modalities، schema و فیلدهای اختیاری. وجود نام فارسی یا Unicode را بدون مدرک علت فرض نکنید.
- استخراج خطای کامل و redacted Provider شامل `details` و `fieldViolations` در صورت وجود؛ فقط فیلد و مسیر خراب گزارش شود، نه کل محتوای شخصی یا تصویر.
- مسیر `screen` جداگانه با payload معتبر/نامعتبر بررسی شود تا مشخص شود آیا 400 از serialization عمومی Gemini، route خاص، image MIME/base64 یا درخواست name-related می‌آید.
- خطا نباید به‌عنوان safety/content filter ترجمه شود مگر پاسخ ساختاریافتهٔ Provider صریحاً همین را بگوید؛ UI باید نوع خطای واقعی و امکان retry را نشان دهد.

**معیار بستن:** علت با payload/correlation ID قابل بازتولید و یک فیلد/پارامتر مشخص یا محدودیت مستند Provider تعیین شود؛ درخواست‌های نام فارسی و screen معتبر بدون 400 اجرا شوند؛ گزارش خطا علت امنیتی حدسی نسازد و دادهٔ خصوصی را افشا نکند.

**پیشرفت 2026-12-25 (۲):** تاریخچه‌ای که با نقش model شروع می‌شد یا نقش تکراری داشت مرتب می‌شود؛ نام‌های بدون شماره (مثل gemini-helium و flash-latest) هم thoughtSignature می‌گیرند؛ خطای 400 شکل درخواست (مدل، ترتیب نوبت‌ها، تعداد ابزار) را بدون متن نشان می‌دهد. علت قطعی هنوز با خطای واقعی تأیید نشده.

**یافتهٔ کد:** thoughtSignature داخل `call.id` حمل می‌شود و سقف ۲۵۶ نویسه فراخوانی ابزارِ دارای امضای بلند را «invalid tool call id» رد می‌کرد. اصلاح شد (فقط خود id محدود است).

## BUG-122 — نشانگر دائمی وضعیت Real-time Vision در Island

**نیاز مشاهده‌پذیری UI:** در Island یک نشانگر بسیار کوچک و ثابت در لبهٔ بالایی صفحه نمایش داده شود تا کاربر فوراً بفهمد Real-time Vision واقعاً فعال است یا نه. این نشانگر تزئینی یا متصل به toggle نیست؛ باید از state معتبر Backend/Runtime تغذیه شود.

**پیشرفت 2026-12-25:** نشانگر دید زنده در Island از وضعیت Runtime (vision.live_status و voice.status) اضافه شد؛ کلیک‌گذر است و در حالت خاموش پنهان می‌شود. نیازمند تست واقعی روی Windows، DPI و چندمانیتور.

**باقی‌مانده:**
- یک آیکون/نشانگر جمع‌وجور و همیشه‌قابل‌مشاهده در بالای صفحه/Island پیاده‌سازی شود؛ در حالت فعال با glow ظریف متمایز باشد.
- stateهای `disabled`، `starting`، `active`، `stalled`، `reconnecting` و `error` از منبع واحد و واقعی به UI برسند؛ فعال بودن Setting یا وجود Worker به‌تنهایی active محسوب نشود.
- active فقط وقتی نمایش داده شود که Capture تازه و Transport/Live Session معتبر باشد؛ هنگام stale شدن frame، قطع Session یا خطای ارسال، نشانگر فوراً به state مناسب تغییر کند.
- دسترس‌پذیری، tooltip/title، مزاحمت بصری کم، DPI، چندمانیتور و visibility در layoutهای مختلف Island تست شوند.

**معیار بستن:** نشانگر در Island به‌صورت پایدار قابل مشاهده باشد؛ وضعیت واقعی Vision را بدون false-positive منعکس کند؛ در حالت stalled/disconnected هرگز active نشان داده نشود؛ تغییر state بدون refresh دستی UI انجام شود.


---

باگ را فقط پس از تست مرتبط و تأیید معیار بستن حذف کنید. کار معماری/بهینه‌سازی که باگ نیست در `PROJECT_TRACKER.md` می‌ماند.


## BUG-123 — قفل‌شدن تعویض تب هنگام تولید پاسخ

**رفتار مشاهده‌شده:** وقتی Kira در حال تولید پاسخ است، کاربر نمی‌تواند به تب دیگری سوییچ کند. این رفتار تعامل چندگفتگویی را مختل می‌کند؛ تولید پاسخ در یک Conversation نباید کل نوار تب یا انتخاب Conversation را قفل کند.

**الزام تکمیلی — ممنوعیت علت‌تراشی دربارهٔ فرآیند داخلی:**
- وقتی کاربر می‌پرسد «چرا طول کشید؟»، «چه چیزی را بررسی کردی؟» یا «چه مکانیزمی باعث خطا شد؟»، مدل نباید از دانش عمومی دربارهٔ LLMها، Guardrails یا معماری احتمالی، شرحی اول‌شخص و قطعی از اتفاق همین درخواست بسازد.
- Runtime باید برای همان request یک diagnostic summary ساختاریافته و قابل اعتماد فراهم کند؛ شامل stageهای واقعاً اجراشده، duration هر stage، علت terminal/error در صورت وجود و correlation ID. فقط همین دادهٔ معتبر مبنای توضیح علّی است.
- اگر Runtime هیچ event یا telemetryای برای Guardrails/فیلتر تطبیقی ثبت نکرده، مدل حق ندارد وجود یا اجرای آن را ادعا کند. اگر مرحله‌ای اجرا شده اما duration/نقشش ثبت نشده، فقط اجرای آن را با قید محدودیت بیان کند و آن را علت تأخیر نداند.
- سه سطح پاسخ را از هم جدا کنید: «مشاهدهٔ ثبت‌شده» (event/trace واقعی)، «استنباط محتمل» (با برچسب احتمال و شواهد مشخص)، و «نامعلوم» (نبود شواهد کافی). استنباط هرگز نباید به واقعیت قطعی تبدیل شود.
- توضیح مدل دربارهٔ فکرکردن/فرآیند داخلی نباید زنجیرهٔ فکر خصوصی یا روایت ساختگی از فعالیت‌های پنهان را افشا/اختراع کند؛ فقط خلاصهٔ عملیاتی قابل مشاهده و diagnostics مجاز را گزارش کند.
- برای خطای That request failed and is closed، متن خطا به‌تنهایی علت را مشخص نمی‌کند. مدل نباید آن را به Guardrails، بررسی نام، حریم خصوصی یا هیچ علت دیگری نسبت دهد مگر trace همان request این رابطه را اثبات کند.
- تست‌های مکالمه‌ای صریح اضافه کنید: سؤال نام در چت جاری/جدید، «چرا مکث کردی؟»، «آیا فیلتر امنیتی فعال شد؟»، و همان سؤال هنگام نبود telemetry. در نبود evidence، پاسخ مورد انتظار باید روشن بگوید علت دقیق از اطلاعات موجود قابل تعیین نیست.
- پاسخ‌های آزمون را از نظر ادعای بی‌پشتوانه دربارهٔ Guardrails، privacy scan، internal checks، ابزارها و Provider بررسی کنید؛ ادعاهای ساخته‌شده باید regression failure باشند.

**باقی‌مانده:**
- مسیر stateهای streaming/busy در UI و Host بررسی شود تا مشخص شود چه چیزی tab selection یا pointer interaction را غیرفعال می‌کند؛ از جمله overlay، event capture، focus trap، shared loading state و قفل سراسری Conversation.
- تعویض تب در زمان تولید پاسخ، tool call، پاسخ طولانی، خطا، cancellation و پایان stream آزمایش شود.
- پاسخ در تب قبلی باید بدون توقف، جابه‌جایی اشتباه مقصد یا نشت پیام به تب فعال ادامه یابد؛ هر تب state مستقل خود را حفظ کند.
- بازگشت به تب قبلی باید stream و وضعیت درست همان Conversation را نشان دهد؛ کلیک سریع بین چند تب نباید subscription/listener تکراری یا پاسخ duplicate بسازد.
- رفتار در تب‌های متعدد، پنجره‌های مختلف و اندازه/چیدمان‌های پشتیبانی‌شدهٔ UI بررسی شود.

**معیار بستن:** کاربر در تمام مراحل پاسخ‌گویی بتواند آزادانه تب‌ها را عوض کند؛ پاسخ در Conversation اصلی ادامه یابد و فقط همان تب به‌روزرسانی شود؛ هیچ تب دیگری قفل یا آلوده نشود؛ تست regression برای streaming و cancellation پاس شود.

**پیشرفت 2026-12-25:** تعویض تب حین تولید پاسخ باز است (commit 2d02748a6). نیازمند تست واقعی روی Windows.

## BUG-124 — عنوان‌گذاری خودکار و معنایی تب‌های گفتگو

**رفتار مشاهده‌شده:** Kira عنوان تب‌ها را متناسب با موضوع گفتگو تولید نمی‌کند؛ در نتیجه تب‌ها نام‌های عمومی/نامناسب دارند و تشخیص گفتگوها از روی نوار تب دشوار است.

**باقی‌مانده:**
- lifecycle فعلی عنوان Conversation/Tab، محل ذخیره و مسیر نمایش در UI بررسی شود؛ مشخص شود عنوان دستی، پیش‌فرض یا تولیدشده از مدل کجا اولویت دارد.
- برای گفتگوهای تازه، پس از دریافت زمینهٔ کافی (نه صرفاً اولین پیام مبهم)، عنوان کوتاه و توصیفی از موضوع اصلی تولید شود؛ عنوان نباید پاسخ کامل یا متن طولانی باشد.
- تولید عنوان از مدل/خلاصهٔ موجود یا خروجی همان درخواست تا حد امکان reuse شود؛ برای عنوان‌گذاری یک API call پرهزینه در هر پیام ایجاد نشود.
- عنوان باید به زبان غالب گفتگو باشد، متن فارسی/Unicode را درست نمایش دهد و از نقل‌قول، prompt injection یا دستورهای داخل محتوای گفتگو به‌عنوان دستور اجرایی پیروی نکند؛ محتوا فقط دادهٔ عنوان‌گذاری است.
- عنوان اولیه پس از روشن‌شدن موضوع قابل اصلاح باشد، اما با هر پیام عادی بی‌دلیل تغییر نکند. عنوان دستی کاربر باید بر عنوان خودکار اولویت داشته باشد و دیگر overwrite نشود.
- طول محدود، حذف whitespace/کاراکترهای نامعتبر، fallback قطعی در صورت خطای مدل، persistence پس از restart و همگام‌سازی بین UI و ChatStore تست شوند.
- عنوان تب‌ها باید از عنوان Conversation همان شناسه استفاده کند؛ جابه‌جایی تب یا تغییر ترتیب نباید عنوان‌ها را به Conversation دیگری متصل کند.

**معیار بستن:** هر Conversation جدید پس از شکل‌گیری موضوع، عنوان کوتاه، دقیق و مرتبط داشته باشد؛ عنوان در تب و تاریخچه یکسان و پایدار بماند؛ عنوان دستی حفظ شود؛ شکست تولید باعث عنوان خالی یا قفل UI نشود؛ تست فارسی، انگلیسی، چندزبانه، restart و چندتب پاس شود.

**پیشرفت 2026-12-25:** عنوان خالی/پیش‌فرض از اولین پیام معنادار کاربر گرفته می‌شود (بدون API اضافه). عنوان مدل‌محور و اصلاح بعدی هنوز انجام نشده.

## BUG-125 — تأخیر پاسخ، خطای بسته‌شدن درخواست و توضیح فنی بدون شواهد

**رفتار مشاهده‌شده:** بعضی سؤال‌ها با تأخیر زیاد پاسخ داده می‌شوند و گاهی خطای `That request failed and is closed` رخ می‌دهد. پس از آن Kira ممکن است علت را به مکانیزم‌هایی مانند «Guardrails»، «فیلتر تطبیقی»، بررسی امنیتی کلمات مربوط به نام یا حریم خصوصی نسبت دهد و ادعا کند همین بررسی باعث مکث شده است. این توضیح فعلاً صرفاً ادعای تولیدشده توسط مدل است و وجود چنین مکانیزم یا رابطهٔ علّی را ثابت نمی‌کند.

**باقی‌مانده:**
- مسیر کامل زمان‌بندی هر درخواست از UI تا Host، صف، Provider، اولین token، تکمیل پاسخ و نمایش نهایی بررسی شود. از timestamp و correlation/request ID موجود استفاده و نقاط فاقد instrumentation مشخص شوند.
- برای هر درخواست، حداقل `submitted_at`، `queue_wait_ms`، زمان شروع Provider، `first_token_ms`، زمان بین tokenها، `request_latency`، retry/fallback، timeout و terminal state ثبت یا سیم‌کشی شوند. زمان انتظار UI و زمان واقعی Provider از هم تفکیک شوند.
- خطای `That request failed and is closed` در مرز تولیدکنندهٔ آن ردیابی شود: مشخص شود درخواست در کدام لایه بسته شده، چه کسی آن را بسته، علت ساختاریافته چه بوده و آیا cancellation، timeout، stream termination، connection reset، provider rejection یا lifecycle race رخ داده است.
- برای تأخیرهای غیرعادی، نمونه‌های واقعی با request ID و مدل/route ثبت شوند؛ مقایسهٔ پرسش نام، پرسش عادی، چت تازه، Memory روشن/خاموش و مسیرهای مختلف Provider انجام شود. هم‌بستگی به‌تنهایی علت محسوب نشود.
- بررسی شود آیا Memory flush، استخراج حافظه، tool routing، queue contention، serialization، retry/fallback یا UI rendering پیش از اولین token یا پس از آن زمان مصرف می‌کند. هزینهٔ هر مرحله جدا اندازه‌گیری شود.
- هیچ Guardrail، فیلتر تطبیقی یا بررسی امنیتی به‌عنوان علت تأخیر گزارش نشود مگر آنکه چنین مرحله‌ای واقعاً در معماری وجود داشته باشد و telemetry همان درخواست اجرای آن و مدت صرف‌شده را اثبات کند.
- قرارداد پاسخ دربارهٔ خطا و latency اصلاح شود: مدل فقط علت‌های موجود در diagnostic context معتبر را بیان کند؛ در نبود شواهد بگوید علت هنوز مشخص نیست و از ساختن توضیح امنیتی، حریم خصوصی یا داخلی خودداری کند. متن خام حساس و اطلاعات محرمانه وارد پاسخ یا log نشوند.
- regression برای تأخیر، timeout، cancellation، stream بسته‌شده، retry، Provider 4xx/5xx، Memory failure و پاسخ‌های چندزبانه اجرا شود.

**معیار بستن:** علت تأخیر و خطای بسته‌شدن درخواست با trace و correlation ID در لایهٔ واقعی تعیین‌پذیر باشد؛ latency هر مرحله قابل‌اندازه‌گیری باشد؛ گلوگاه‌های اثبات‌شده اصلاح شوند؛ و Kira هیچ علت داخلی یا امنیتی را بدون شواهد runtime به‌عنوان واقعیت به کاربر اعلام نکند.

**پیشرفت 2026-12-25:** قاعدهٔ «علت نساز» به راهنمای Chat/Live و یادداشت درخواست ناموفق اضافه شد. timing و correlation هنوز انجام نشده.

**پیشرفت 2026-12-25 (۲):** رکورد `chat/request` در telemetry اکنون trace_id، queue_wait_ms، first_token_ms، مدت کل، error_code و error_detail دارد. اندازه‌گیری جدای مراحل Memory/tool هنوز نیست.

**پیشرفت 2026-12-27:** یک انتظار همگام در مسیر پاسخ پیدا شد: `memory_block` پیش از Gateway برای `flush_observations()` تا ۵ ثانیه منتظر صف Memory می‌ماند. مسیر Chat اکنون از `flush_observations_with_timeout(25ms)` استفاده می‌کند؛ در صورت عقب‌بودن صف، پاسخ با آخرین snapshot پایدار ادامه می‌یابد و کارهای صف حذف نمی‌شوند. API پنج‌ثانیه‌ای برای عملیات مدیریتی حفظ شد. رخداد `chat_memory_sync` زمان انتظار، بودجه و حالت deferred را ثبت می‌کند. زمان ذخیرهٔ همگام Emotion و مراحل تاریخچه، compaction، Emotion context و Context build نیز به telemetry اضافه شده‌اند. شکست Handshake سرور MCP در کد فعلی روی Worker راه‌اندازی می‌شود و به‌تنهایی شواهدی برای توقف مسیر عادی پاسخ Chat نیست.

**اعتبارسنجی 2026-12-27:** Workflow کامل `Emotion Persistence Boundary` روی هر دو runner لینوکس و Windows موفق شده است؛ شامل `aone-app --lib` (که تست مهلت Flush را اجرا می‌کند)، Host SQLite adapter، Host scope/parity، بازیابی Runtime و تست‌های Emotion. مسیر جدید timeout در هر دو سیستم کامپایل و تست شده است. یک wrapper داخلیِ بدون استفاده نیز حذف شد تا warning تازه‌ای باقی نماند. Workflow جامع Windows Desktop برای HEAD جدید در صف اجرا قرار دارد.

**تکمیل محافظ صف (2026-12-27):** هر Flush barrier شناسهٔ یکتا دارد؛ اگر مهلتش تمام شود و Worker هنوز آن را از صف برنداشته باشد، همان marker حذف می‌شود تا Timeoutهای متوالی صف bounded را با markerهای بی‌مصرف پر نکنند. تست regression حذف marker باقی‌مانده را هم assert می‌کند. مصرف‌کنندهٔ Worker با ساختار جدید Flush هماهنگ شد. Workflow مربوط به Emotion اکنون فایل‌های تو‌در‌توی Memory و Chat را هم trigger و rustfmt همان فایل‌ها را بررسی می‌کند. اجرای اول فقط اختلاف‌های قالب‌بندی را گزارش کرد؛ فرمت اصلاح شد و اجرای مجدد با شناسهٔ `52026916937` شروع شده است؛ `rustfmt` روی هر دو Runner موفق شده، تست App در Linux در حال اجراست و Runner ویندوز از مرحلهٔ قالب‌بندی عبور کرده است.

**باقی‌مانده برای بستن BUG-125:** یک trace واقعی از درخواست کند با همان request ID لازم است تا نسبت زمان پیش‌مدل به Provider/stream/UI اندازه‌گیری و علت دقیق `That request failed and is closed` در مرز تولیدکننده‌اش مشخص شود. تا آن زمان این باگ عمداً `[~]` باقی می‌ماند؛ کاهش گلوگاه Memory و افزودن instrumentation به‌تنهایی اثبات رفع کامل مشکل Stream نیست.

**یادداشت فنی 2026-12-27 — خطای INVALID_ARGUMENT و تأخیر Helium:**
- در لایهٔ Rust، mapper پاسخ Google می‌تواند `fieldViolations` را فقط به‌صورت مسیرهای مجاز و بدون متن/محتوای درخواست استخراج کند. مسیر Chat تا پیش از این، در UI فقط HTTP status و reason را نشان می‌داد و مسیر فیلد را پنهان می‌کرد.
- `ui/src/chat/request-error.js` اکنون مسیرهای allowlist‌شدهٔ `field=...` و خلاصهٔ بی‌محتوای `[model=... turns=... tools=...]` را با allowlist دوم نمایش می‌دهد. prompt، message body، کلید و متن خام Provider در UI چاپ نمی‌شوند. regressionهای parser شامل فیلد حساس، شکل malformed، متن نامطمئن و مسیر معتبر اضافه شده‌اند.
- اعتبارسنجی UI در Workflow `52033512877` روی commit `101d4f9` موفق شد: bridge contracts، TypeScript/JavaScript typecheck، UI tests و production build همگی Pass. اجرای اولیهٔ `52033452669` به علت escape اشتباه در regex در typecheck شکست خورد؛ regex اصلاح شد و اجرای بعدی موفق شد.
- مستندات رسمی Gemini Helium می‌گوید API دارای `thinkingLevel` است و سطوح `MINIMAL/LOW/MEDIUM/HIGH/XHIGH` را می‌پذیرد؛ مقدار پیش‌فرض `HIGH` است. وقتی Kira در effort picker گزینهٔ «پیش‌فرض» را نگه می‌دارد، کد پارامتر را حذف می‌کند و در نتیجه default خود Provider اعمال می‌شود. این می‌تواند روی latency اثر بگذارد، اما تا ثبت trace مدل/route و زمان اولین token، علت انحصاری کندی فرض نمی‌شود.
- از تغییر آزمایشی default به `MEDIUM` صرف‌نظر شد تا انتخاب پیش‌فرض Helium بدون اجازهٔ مالک override نشود؛ انتخاب‌های صریح effort همچنان دست‌نخورده‌اند. `Gemini Provider Reliability` با شناسهٔ `52033701085` روی Windows/Linux برای HEAD فعلی در حال اجراست.

## BUG-126 — اعمال سطح تلاش فکری در درخواست واقعی Provider

**پیشرفت 2026-12-27:** مسیر کد تغییر کرده تا انتخاب Effort در Manual Route و حالت Failover خاموش نیز به Adapter مدل برسد. بنابراین ثبت قبلی که می‌گفت کد هنوز اصلاح نشده، منسوخ است. با این حال، صرف انتقال مقدار در کد اثبات نمی‌کند که payload واقعی Provider سطح درست را دریافت کرده است.

**رفتار مورد انتظار:** انتخاب `MINIMAL/LOW/MEDIUM/HIGH/XHIGH` باید برای مدل‌های پشتیبانی‌شده در تمام مسیرهای استفاده از Provider به پارامتر مؤثر درخواست برسد. حالت Default باید عمداً override نفرستد. مدل‌هایی که این قابلیت را ندارند نباید کنترل Effort فعال یا رفتار جعلی نشان دهند.

**یافته‌های سورس قبلی:**
- UI انتخاب Effort را از طریق اولویت‌های مدل ذخیره می‌کند؛ مقدار صفر حالت Default است.
- Adapter Gemini فقط برای مدل منطبق، `generationConfig.thinkingConfig` را اضافه می‌کند.
- مسیرهای Manual Route و Failover خاموش قبلاً از فراخوانی دارای side effect در `chat_fallback_models` عبور نمی‌کردند؛ اصلاح ۲۷ دسامبر این شکاف را هدف گرفته است.

**باقی‌مانده:**
- تست Rust برای تمام ترکیب‌های Manual Route روشن/خاموش، Failover روشن/خاموش، Default و پنج سطح Effort اجرا و نتیجه ثبت شود.
- تست UI برای تغییر سطح، تغییر مدل، reload انتخاب‌گر و persistence اولویت مدل انجام شود.
- یک درخواست واقعی روی Windows با correlation ID ثبت و model ID، route، Effort انتخاب‌شده و Effort مؤثر در payload با هم تطبیق داده شوند؛ prompt، متن گفتگو و کلید ثبت نشوند.
- اثبات شود مدل‌های فاقد پشتیبانی Effort پارامتر نامعتبر دریافت نمی‌کنند.
- اثر LOW/MEDIUM بر first-token latency فقط با نمونه‌های هم‌شرایط و دادهٔ واقعی گزارش شود؛ کاهش latency از پیش فرض نشود.

**معیار بستن:** UI، Catalog و payload در همهٔ مسیرهای Route هم‌خوان باشند؛ Default بدون override بماند؛ regressionهای Rust/UI و درخواست واقعی Provider موفق باشند.

**وضعیت:** [~] اصلاح مسیر کد گزارش شده؛ تست کامل ماتریس و اثبات payload واقعی باقی است.

## BUG-127 — خطای TypeScript در Theme Picker و توقف Windows Installer

**رفتار مشاهده‌شده:** در اجرای قبلی Workflow `Windows Desktop Installer`، مرحلهٔ UI typecheck به علت سه خطای جدید در `ui/src/theme-picker.js` شکست خورد و ساخت Installer اجرا نشد. خطاها در خطوط ۴۲ تا ۴۴ مربوط به دسترسی به `dataset` و `src` روی نتیجهٔ `querySelector` با نوع عمومی `Element` بودند.

**یافتهٔ سورس در HEAD بازبینی‌شده:** `ui/src/theme-picker.js` همچنان نتیجهٔ `doc.querySelector(".aone-identity-portrait")` را بدون narrow/cast نوعی در متغیر `image` نگه می‌دارد و سپس `image.dataset` و `image.src` را استفاده می‌کند. بنابراین علت TypeScript قابل مشاهده و هنوز نیازمند اصلاح است.

**شواهد CI:**
- اجرای قبلی `Windows Desktop Installer` با شناسهٔ `52140738943` شکست خورده بود؛ Rust و Host checks آن اجرا موفق بودند اما UI typecheck شکست خورد و NSIS Installer/Upload اجرا نشد.
- اجرای `Windows Desktop Installer` برای HEAD `b8ef460350425a49a6fd2474e07ce46633febd17` با شناسهٔ `52170433715` هنگام بازبینی در حال اجرا بود؛ نتیجهٔ نهایی آن در این ثبت هنوز معلوم نیست.

**باقی‌مانده:**
- نوع عنصر Portrait به‌صورت امن و سازگار با DOM typings محدود شود؛ از cast بی‌پشتوانه یا خاموش‌کردن typecheck استفاده نشود.
- TypeScript/JavaScript typecheck و تست‌های UI اجرا شوند.
- Workflow Windows Desktop Installer دوباره بررسی شود؛ ساخت NSIS و Upload باید واقعاً اجرا و موفق شوند.

**معیار بستن:** typecheck بدون خطای جدید، تست‌های UI موفق و Windows Installer روی HEAD اصلاح‌شده ساخته شود. صرف سبز بودن یک workflow نامرتبط کافی نیست.

**وضعیت:** [~] علت سورس مشخص است؛ اصلاح و تأیید CI باقی است.


---

# باگ‌ها و نیازمندی‌های اختصاصی Android

موارد این بخش فقط مربوط به اپلیکیشن **Kira-Android** هستند و نباید به‌عنوان کار یا تغییر سورس Kira دسکتاپ تفسیر شوند. وضعیت همهٔ موارد تا زمان بررسی پیاده‌سازی Android باز است؛ صرف ثبت نیازمندی به معنی اثبات وجود یا رفع آن در کد نیست.

## BUG-129 — نظم بصری و چیدمان اصلی رابط Android

**رفتار مورد انتظار:**
- چیدمان کلی اپ منظم، هم‌تراز و دارای سلسله‌مراتب بصری روشن باشد؛ اجزای فعلی نباید پراکنده یا شلوغ به نظر برسند.
- متن خوشامدگویی `Good evening darling` در بالا-چپ قرار بگیرد.
- Filter، Search و Ready در بخش بالایی سمت چپ قرار بگیرند.
- تب Chat در مرکز نوار تب‌ها قرار بگیرد.
- تب گفتگو به سمت چپ منتقل شود؛ جزئیات رفتار سوایپ در BUG-131 پیگیری می‌شود.

**معیار پذیرش:** چیدمان در اندازه‌های مختلف صفحه و حالت‌های portrait/landscape پشتیبانی‌شده بررسی شود؛ هم‌پوشانی، بریدگی، فاصله‌گذاری نامنظم یا جابه‌جایی ناخواسته وجود نداشته باشد.

## BUG-130 — ساختار Settings و گزینه‌های Appearance در Android

**باقی‌مانده:**
- گزینهٔ Font Size از رابط تنظیمات حذف شود.
- انتخاب Language به منوی Appearance اضافه شود.
- Memory و Voice در فهرست تب‌ها/بخش‌های Settings قرار بگیرند.
- کنترل Light/Dark Mode از محل فعلی به Settings و بالای فهرست گفتگوها منتقل شود.

**معیار پذیرش:** همهٔ گزینه‌ها در محل مشخص و سازگار با ساختار ناوبری Android در دسترس باشند؛ تنظیمات پس از بستن و بازکردن برنامه حفظ شوند و انتقال کنترل Theme باعث ایجاد دو مرجع متناقض نشود.

## BUG-131 — ناوبری لمسی و سوایپ در منوها و گفتگوها

**رفتار مورد انتظار:**
- منوها و بخش‌های قابل‌ناوبری از سوایپ طبیعی پشتیبانی کنند.
- تب گفتگو در سمت چپ قرار بگیرد و گفتگوها با سوایپ باز شوند.
- حرکت افقی درون محتوای چت با gesture ناوبری تداخل نکند و کنترل‌های داخل صفحه ناخواسته فعال نشوند.

**معیار پذیرش:** سوایپ در هر دو جهت، لمس کوتاه، اسکرول عمودی و تعامل با کنترل‌های داخل چت در دستگاه واقعی تست شوند؛ gestureها مقصد اشتباه را باز نکنند.

## BUG-132 — ناپدیدشدن تب‌ها هنگام بازشدن صفحه‌کلید

**رفتار مشاهده‌شده:** با بازشدن صفحه‌کلید Android، تب‌ها ناپدید می‌شوند یا از دسترس خارج می‌شوند.

**باقی‌مانده:** رفتار Window Insets و حالت resize/pan، ارتفاع صفحه‌کلید، ناحیهٔ قابل‌اسکرول و محل قرارگیری نوار تب بررسی شود.

**معیار پذیرش:** هنگام فوکوس فیلد چت و بازشدن کیبورد، تب‌ها و کنترل‌های ناوبری قابل‌دسترسی بمانند؛ محتوای ورودی پوشانده نشود و پس از بسته‌شدن کیبورد layout به وضعیت صحیح برگردد.

## BUG-133 — اسکرول چت و دنبال‌کردن انتهای گفتگو

**رفتار مشاهده‌شده:** اسکرول‌بار چت درست کار نمی‌کند، موقعیت اسکرول می‌پرد و هنگام دریافت پیام جدید در انتهای گفتگو پایدار نمی‌ماند.

**باقی‌مانده:** رفتار auto-follow، تشخیص فاصلهٔ کاربر از انتهای لیست، تغییر ارتفاع پیام‌های streaming، بارگذاری تاریخچه و محاسبهٔ موقعیت اسکرول بررسی شود.

**معیار پذیرش:** اگر کاربر نزدیک انتهای گفتگو باشد، پیام جدید بدون پرش دنبال شود؛ اگر عمداً به بالا رفته باشد، موقعیت او حفظ شود و نشانگر بازگشت به انتها درست عمل کند.

## BUG-134 — جایگاه Chat Composer و کنترل‌های مدل/Effort

**باقی‌مانده:**
- جای فیلد نوشتن پیام در صفحهٔ چت اصلاح و در حالت‌های کیبورد باز/بسته پایدار شود.
- کنترل انتخاب Effort و مدل در محل قابل‌دسترسی و بدون شلوغ‌کردن Composer قرار بگیرد.
- کنترل‌ها در صفحه‌های کوچک و هنگام بازشدن کیبورد از دید خارج یا زیر عناصر دیگر پنهان نشوند.

**معیار پذیرش:** تغییر مدل و Effort از UI Android ممکن باشد، انتخاب‌ها به درخواست واقعی ارسال شوند و چیدمان Composer در حالت‌های مختلف صفحه و کیبورد قابل استفاده بماند.

## BUG-135 — ورودی صوتی و تبدیل گفتار به متن

**رفتار مورد انتظار:** دکمهٔ میکروفن برای ضبط/ارسال ورودی صوتی به Composer اضافه شود و امکان تبدیل گفتار به متن با Google Speech-to-Text فراهم باشد.

**باقی‌مانده:** چرخهٔ permission میکروفن، شروع/توقف ضبط، لغو، خطای سرویس، نمایش متن تشخیص‌داده‌شده و ارسال یا ویرایش آن بررسی و پیاده‌سازی شود.

**معیار پذیرش:** کاربر بتواند با اجازهٔ صریح میکروفن صحبت کند، متن تشخیص‌داده‌شده را پیش از ارسال ببیند و در صورت لغو یا رد permission ضبط ناخواسته‌ای انجام نشود.

## BUG-136 — Island Mode در Android

**رفتار مورد انتظار:** قابلیت Island Mode به اپ Android اضافه شود و وضعیت‌ها/تعامل‌های موردنیاز آن با محدودیت‌های نسخه‌های پشتیبانی‌شدهٔ Android سازگار باشند.

**باقی‌مانده:** طراحی رفتار، lifecycle، permissionها، محدودیت‌های پس‌زمینه و سازگاری نسخه‌های Android بررسی و سپس پیاده‌سازی شود.

**معیار پذیرش:** Island در سناریوهای foreground/background، چرخش صفحه، توقف و راه‌اندازی مجدد برنامه رفتار پایدار داشته باشد و بدون permission لازم فعال نشود.

## BUG-137 — Live Vision در Android

**رفتار مورد انتظار:** قابلیت Live Vision برای دریافت و استفاده از تصویر زنده در اپ Android فراهم شود.

**باقی‌مانده:** مسیر Camera permission، شروع/توقف capture، ارسال فریم، وضعیت فعال/غیرفعال، خطاهای دوربین/شبکه و توقف امن در background بررسی شود.

**معیار پذیرش:** وضعیت Vision فقط زمانی فعال گزارش شود که capture و مسیر ارسال واقعاً برقرار باشند؛ لغو رضایت یا توقف نشست باید capture را متوقف کند.

## BUG-138 — همگام‌سازی Android با upstream آوان (AOne)

**رفتار مشاهده‌شده/نیازمندی:** نسخهٔ Android باید تغییرات موردنیاز محصول آوان را از upstream مشخص و به‌روز دریافت کند، بدون اینکه قابلیت‌ها و تنظیمات اختصاصی Android ناخواسته overwrite شوند.

**باقی‌مانده:** منشأ upstream، سیاست انتخاب commit/tag، نگاشت فایل‌ها، نقاط divergence و روش حل تعارض مشخص شود؛ همگام‌سازی نباید به کپی کورکورانه یا وابستگی به مسیر دسکتاپ تبدیل شود.

**معیار پذیرش:** فرایند تکرارپذیر و مستند باشد؛ نسخهٔ upstream قابل‌ردیابی باشد؛ تغییرات Android-only حفظ شوند و build از سورس همگام‌شده قابل انجام باشد.

## BUG-139 — نصب به‌روزرسانی APK روی نسخهٔ قبلی بدون Package/Signature error

**رفتار مشاهده‌شده:** نصب APK نسخهٔ جدید روی نسخهٔ قبلی باید بدون حذف برنامه، خطای package/signature یا پاک‌شدن داده‌های کاربر انجام شود.

**یافته‌های فعلی:**
- شناسهٔ Tauri در `ui/src-tauri/tauri.conf.json` برابر `com.kira.desktop` است و باید در تمام نسخه‌های همان خط انتشار ثابت بماند.
- مسیر Legacy در `legacy-android/app/build.gradle.kts` از `applicationId = "ai.kira.mobile"` استفاده می‌کند؛ بنابراین باید package نسخهٔ واقعاً نصب‌شدهٔ قبلی با APK جدید تطبیق داده شود. این دو شناسه قابل‌جایگزینی مستقیم نیستند.
- Workflow فعلی برای نگهداری Debug keystore به GitHub Actions cache متکی است؛ cache تضمین دائمی برای حفظ کلید امضا نیست. برای انتشار قابل‌اتکا باید یک signing key پایدار و امن خارج از سورس کنترل نگه‌داری شود.
- `versionCode` هر نسخهٔ منتشرشده باید از نسخهٔ قبلی بیشتر باشد.
- آخرین گزارش Build در `android/BUILD.md` نشان می‌دهد build پیش از تولید APK در `android/native.py` و assertion مربوط به anchor چیدمان Island شکست خورده است؛ بنابراین فعلاً APK تازه‌ای برای تست نصب تولید نشده است.

**باقی‌مانده:**
- package واقعی APK قبلی و جدید با ابزارهای APK بررسی و یکسان‌بودن application ID برای همان مسیر انتشار اثبات شود؛ در صورت تفاوت package، مسیر مهاجرت جداگانه لازم است.
- امضای APKهای متوالی با گواهی یکسان و پایدار تأیید شود؛ کلید خصوصی نباید وارد repository شود.
- افزایش یکنواخت `versionCode` در workflow تضمین شود.
- شکست `android/native.py` ریشه‌یابی و اصلاح شود تا APK جدید واقعاً ساخته شود.
- APK جدید با `apksigner verify --print-certs` و `aapt dump badging` یا ابزارهای معادل بررسی شود و سپس نصب روی نسخهٔ قبلی بدون uninstall و با حفظ داده‌ها آزمایش شود.

**معیار پذیرش:** APK نسخهٔ جدید با همان application ID، گواهی امضای یکسان و versionCode بالاتر روی نسخهٔ قبلی نصب/به‌روزرسانی شود؛ داده‌های برنامه باقی بمانند؛ build و تأیید امضا موفق باشند. تست نصب واقعی روی دستگاه Android باید ثبت شود.
