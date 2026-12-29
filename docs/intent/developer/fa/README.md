---
source: ../README.md
source-hash: 28d842f1dcaa
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [README.md](../README.md)

# Intent: MultiMuse باید چه کار کند، چه کسی تصمیم گرفته، و چرا

حافظه‌ی پروژه‌ی MultiMuse در `docs/intent/` قرار دارد:

| کجا | برای چه کسی | چه چیزی دارد |
| --- | --- | --- |
| The tracker: [GitHub project aliarabbasi5155/7](https://github.com/users/aliarabbasi5155/projects/7) (و Linear team `PRJ`، Project `MultiMuse`) | اول از همه Ali؛ ابزارهای AI | هر task: status، type، area، تگ‌های Scope، **کجا ایستاده**، **قدم بعدی**، updateها و تصمیم‌هایش، یک خلاصه‌ی فارسی؛ فقط از طریق `scripts/intent_tasks.py` تغییر می‌کند (`tracker.toml`، DEV-3) |
| `developer/` (همین‌جا) | ابزارهای AI؛ Ali برای جزئیات | این قواعد، تصمیم‌ها با ذکر تصمیم‌گیرنده و دلیل، سؤال‌های باز، پیشنهادها، داده‌ها، تاریخچه |
| [`user/`](../../user/fa/getting-started.md) | کاربرهای نهایی | راهنمای کاربر کوتاه و غیرتخصصی، فقط وقتی رفتار قابل‌مشاهده برای کاربر عوض شود به‌روز می‌شود |
| [`flows/`](../../flows/fa/replies.md) | هر دو | مسیرهای کاربر در featureها، هر کدام با یک diagram که نشان می‌دهد چه چیزی عوض شده |

`docs/intent/` و هر پوشه (`developer/`، `flows/`، `user/`) یک زیرپوشه‌ی `fa/` دارند: یک نسخه‌ی خواندنی فارسی که یک مدل ارزان می‌سازد (*نسخه‌های خواندنی* پایین‌تر). ابزارهای AI همه‌اش را می‌نویسند؛ Ali tracker و `user/` را می‌خواند، و `developer/` را وقتی جزئیات بخواهد. «کاربر» در ادامه یعنی کسی که در session فعلی prompt می‌دهد. قواعد کاری کلی (project mode، silent/tell/ask، سؤال‌ها، header پاسخ، commitها) در `AGENTS.md` سراسری از ریپوی `intent-system` است؛ این فایل قواعد همین docs را اضافه می‌کند. designها و runbookهای بلندتر در جای خودشان می‌مانند (مثلاً `../../<runbook>.md`)؛ فایل‌های intent به آن‌ها link می‌دهند.

## چطور یک ورودی را بخوانیم

> - **BIL-2 · پرداخت ناموفق حساب را ۷ روز قابل‌استفاده نگه می‌دارد، بعد آن را به پلن رایگان منتقل می‌کند.** — grace period `user:sara` 2026-05-10؛ ایمیل‌های reminder `ai:codex` 2026-05-11 (Why: روزهای retry پیش‌فرض Stripe) · needs-review
>
> خواندن: *ID · خود تصمیم.* Why (اگر معلوم است). — *label* *date* · *status* · *link به code/doc*

| Label | معنی | آیا AI می‌تواند عوضش کند؟ |
| --- | --- | --- |
| `user:<name>` | آن شخص درخواستش کرده (prompt، chat، یا doc). | فقط بعد از پرسیدن (ببینید *Conflicts*). |
| `approved:<name>` | یک AI پیشنهادش داده و آن شخص صریحاً با **همین** مورد موافقت کرده. | فقط بعد از پرسیدن. |
| `ai:<tool>/<model>` | یک AI موقع پیاده‌سازی انتخابش کرده، از جمله مواردی داخل یک plan که کسی کل آن را بدون بحث درباره‌ی آن‌ها تأیید کرده. | بله، با یک خط history. |
| `unknown` | منشأ پیدا نشد (مثلاً کارهای قبل از تاریخچه‌ی ذخیره‌شده‌ی chat). | بله، با یک خط history؛ اگر کاربرهای نهایی متوجهش می‌شوند، اول بپرسید. |

- `<name>` همان label آن شخص در جدول *People* در [dev-workflow.md](dev-workflow.md) است، که با `git config user.name` پیدا می‌شود. اگر در جدول نیست: اسمش را بپرسید و یک ردیف اضافه کنید. هرگز حدس نزنید.
- ورودی‌های `ai` و `unknown` **هیچ‌کس** نیستند جزو نیازمندی‌های کسی، هرچقدر هم قدیمی باشند. خیلی از ورودی‌های `ai` عادی‌اند؛ لازم نیست کسی همه‌شان را review کند. اگر model دقیق خودتان را نمی‌دانید، فقط اسم tool را بنویسید (`ai:codex`).
- **Approval فقط صریح است:** «approve LX-3»، یا «ok به همه‌ی این‌ها» درست بعد از این‌که یک AI فهرست IDها را آورد. رفتن سراغ یک feature دیگر هیچ چیزی را approve نمی‌کند.
- ✳️ بخشی را نشان می‌دهد که کسی درخواستش نکرده (اضافه‌ی یک AI). در task و PR به یک شکل نمایش داده می‌شود، تا Ali بتواند بگوید «حذفش کن».
- یک ورودی می‌تواند بعد از label خود یک **status** داشته باشد:
  - `needs-review`: یک AI از یک نفر می‌خواهد تأییدش کند (یک انتخاب مهم و نامطمئن، یا یک تغییر جزئی در ورودی `user:*`/`approved:*`). در *Open questions* هم بیاوریدش.
  - `rejected <date> by <name>: <what they want instead>`: آن شخص گفته نه، و code هنوز ممکن است آن کار را بکند. یک task جایگزین را می‌سازد؛ وقتی ساخته شد، آن را به‌عنوان `user:<name>` ثبت کنید و ورودی ردشده را به *History* ببرید.

## بخش‌های فایل یک area

1. **Summary**، و برای featureها یک **User story**.
2. **Decisions**: محصول الان چه کار می‌کند، و چه کسی تصمیمش را گرفته. تصمیم‌های جایگزین‌شده یا ردشده به **History** در پایین منتقل می‌شوند، هر کدام یک خط.
3. **Data** (جدول‌های DB و فیلدهای کلیدی) برای featureهایی که چیزی ذخیره می‌کنند.
4. **Notable fixed bugs**: فقط آن‌هایی که ارزش دارد دوباره واردشان نکنیم.
5. **Open questions**: تصمیم‌هایی که هنوز گرفته نشده، همراه با آنچه برای گرفتنشان لازم است.
6. **Recommendations**: پیشنهادها، تصمیم‌گرفته‌نشده. ردشده‌ها به‌صورت یک خط می‌مانند.

کار در tracker است (DEV-3)، هرگز این‌جا نیست: یک صفحه به task لینک می‌دهد، status آن را با خود ندارد. شکل صفحه‌ی v5 (یک summary حداکثر ۱۰ خطی، جزئیات جمع‌شده، یک خط History به ازای هر PR مرج‌شده) در `references/area-files.md` از skill `intent` است؛ صفحه وقتی دوباره شکل می‌گیرد که دفعه‌ی بعد روی area آن کار شود.

یک feature می‌تواند در front matter خودش project mode خود را تعیین کند با `mode: ai-driven` (یا `user-driven`، `combined`)؛ وگرنه mode داخل `AGENTS.md` پروژه اعمال می‌شود.

## فایل‌ها

| فایل | Area | IDها |
| --- | --- | --- |
| [product.md](product.md) | MultiMuse چیست، برای چه کسی، نام، انتشار، پلتفرم‌ها | PRD |
| [dev-workflow.md](dev-workflow.md) | آدم‌ها، ابزارهای AI، buildها، همین سیستم | DEV |
| [desktop.md](desktop.md) | اپ desktop: پنجره، rail، paneها و layoutها، تنظیمات، اعلان‌ها، control API | DSK |
| [bridge.md](bridge.md) | آنچه داخل صفحه‌های Muse اجرا می‌شود: وضعیت sign-in، replyها، avatarها، بررسی‌های compatibility | BRG |
| [android.md](android.md) | اپ Android | AND |
| [iphone.md](iphone.md) | iPhone و iPad app | IOS |

یک کار بزرگ یک parent task با sub-taskهاست، هر کدام روی branch خودش (DEV-3).

## قواعد برای ابزارهای AI

### کی باید بخونیم و بنویسیم

1. **Intake:** هر پیام از علی تبدیل می‌شه به task یا taskها رو update می‌کنه (`scripts/intent_tasks.py`: request → Todo، idea → Inbox، یه bug توی یه branch mergeنشده → همون task، کار بیرونی خودش → Do). قبل از ساختن، سرچ کن؛ توی جواب بگو هر آیتم کجا رفت.
2. **قبل از تغییر کد**، task رو بخون (`intent_tasks.py show <id>`)، بخش‌های صفحه‌ی area که `covers:` اون‌ها کد رو شامل می‌شه (`intent_check.py --covering <paths>`)، و `product.md` رو وقتی که product درگیره. اگه یه entry با وضعیت `rejected` به task تو مربوطه، درستش کن یا بهش اشاره کن.
3. **کار** روی branch خود task (`<type>/<number>-<slug>`) از یه `main` تازه، هر بار یه task؛ *Where it stands* و *Next* رو درست نگه دار (`intent_tasks.py edit`). توی همون branch، docها رو update کن:
   - **Intent (`developer/`):** نیازمندی‌های گفته‌شده‌ی علی به‌صورت `user:<name>`؛ انتخاب‌های خودت که واجد شرط هستن (*What to record*) به‌صورت `ai:<tool>/<model>` با یه *Why* کوتاه؛ یه خط history وقتی یه تصمیم عوض می‌شه، مثلاً `History: 2026-12-16 ai:codex — was "X"`؛ bugهای مهم fixشده؛ سؤال‌های باز؛ recommendationها (هر کدوم هم یه task توی Inbox با label *proposal*).
   - **User manual (`user/`):** فقط وقتی رفتار قابل‌دیدن برای user عوض می‌شه، مرحله‌های کوتاه و غیرتکنیکال.
   - **Flows (`flows/`):** صفحه‌های flow که journeyشون عوض شده (*Flows* پایین‌تر).
4. **Hand-off:** `python3 scripts/intent_check.py --stamp <file>` برای هر صفحه‌ای که با کد چک کردی، بعد `python3 scripts/intent_check.py`؛ `python3 scripts/intent_translate.py` برای صفحه‌های عوض‌شده؛ `python3 scripts/intent_tasks.py sync-docs` وقتی docها عوض می‌شن؛ branch رو push کن و یه PR باز کن (`.github/pull_request_template.md`)؛ `python3 scripts/intent_tasks.py move <id> "In Review"`.
5. با header از `AGENTS.md` سراسری جواب بده: چی عوض شد، چطور تست کنی، تصمیم‌هایی که ارزش دونستن دارن، defaultهایی که منتظر OK هستن؛ اسم taskها رو توی **Tasks:** بیار.

### چی رو ثبت کنیم

هدف: هر کسی بتونه بدون خوندن کد جواب بده «چرا این کار رو می‌کنه، و کی تصمیمش رو گرفت؟» و هیچ‌کس از یه button، field یا flow سورپرایز نشه. هر کدوم رو توی یه خط ثبت کن:

- **تصمیم‌ها** (انتخاب‌ها): چیزی که user گفته؛ و انتخاب‌های AI از نوع "tell" و "ask" توی قوانین سراسری:
  - رفتاری که user یا team متوجهش می‌شه: یه feature، flow، default، limit، timing، یا wordingی که مهمه؛
  - یه data shape یا API contract؛
  - یه external service، model یا dependency؛
  - cost، privacy، security؛
  - یه env var یا config value که یه نفر تنظیمش می‌کنه: اسم، نقش، کجا تنظیم می‌شه، و مقدارش وقتی secret نیست؛
  - هر چیزی که بین گزینه‌های واقعی انتخاب شده (توی *Why* اسمشون رو بگو)؛
  - هر چیزی که user می‌بینه و هیچ‌کس درخواستش نکرده (یه button، یه field، یه section، یه admin page)، با علامت ✳️.

تغییرهای از نوع silent رو ثبت نکن: refactorها، naming داخلی، styling نامرئی، testها. تصمیم `ai:*` همیشه یه *Why* کوتاه داره؛ انتخاب‌های غیرمعمول رو توش با `unusual:` tag کن.

### Conflictها: قبل از override کردن بپرس

- **تغییر major توی یه entry از نوع `user:*`/`approved:*`:** وایسا و اول بپرس، با نقل ID اون entry و اینکه کی تصمیمش رو گرفته. major یعنی رفتاری که end userها می‌بینن، data/schema، security/privacy، cost، یه external service، یا چیزی که برگردوندنش سخته.
- **تغییر minor توی یه entry از نوع `user:*`/`approved:*`:** پیاده‌سازی کن، entry رو با `needs-review by <owner>` mark کن، و آخر جوابت بپرس.
- **یه request جدید با یه entry قبلی از نوع `user:*`/`approved:*` تناقض داره:** قبل از پیاده‌سازی بهش اشاره کن و بگو کی تصمیمش رو گرفته. بعد تصمیم جدید رو با اسم user فعلی ثبت کن و قبلی رو به *History* منتقل کن.
- **entryهای `ai`/`unknown`:** آزادانه عوضشون کن، با یه خط history.

### Tasks

Taskها توی tracker هستن، هیچ‌وقت توی این صفحه‌ها (DEV-3). Statusها: Inbox، Backlog، Todo، In Progress، Blocked، In Review، Done، Canceled. Typeها: Feature، Bug، Chore، Spike (تحقیق، بررسی)، Do (فقط علی می‌تونه انجامش بده: یه account، یه key، یه پرداخت، یه setting بیرون از کد؛ دقیقاً بگو چی و کجا). توضیح task با *Where it stands*، *Next* و *Done when* شروع می‌شه، و با *Decisions*، *Code* و یه خلاصه‌ی فارسی تموم می‌شه. تصمیم‌ها در برابر taskها: *Decisions* اینجا توصیف می‌کنن که product الان چی کار می‌کنه؛ انتخابیه که هنوز ساخته نشده توی task خودش می‌مونه.

### فرمت سؤال‌های باز

به طرف چیزی رو بده که برای تصمیم‌گرفتن لازم داره، نه فقط سؤال رو. یه bullet: سؤال با bold، بعد کوتاه: گزینه‌ها و trade-offها (یه جدول کوچیک وقتی چندتاست)، رویه‌ی رایج، اینکه باز گذاشتنش چی رو block می‌کنه، و پیشنهادت. چی بپرسی و چقدر فنی باشی بستگی به mode پروژه داره (`AGENTS.md` سراسری). آخرش بگو کی مطرحش کرده و تاریخ. وقتی یه task بهش ارجاع می‌ده، بهش یه ID بده (`Q-<AREA>-<n>`). وقتی جواب گرفت، تصمیم رو با اسم اون نفر ثبت کن و سؤال رو پاک کن.

### فرمت recommendationها

یه recommendation یه proposal هست، هیچ‌وقت ساخته نمی‌شه تا کسی بگه "do R-X". مشکل‌هایی که یه AI بیرون از task خودش متوجهش شده رو هم شامل می‌شه. کوتاه نگهش دار:

- **فنی** (architecture، code quality، tooling، performance، security): چیه، فایدش، هزینه‌ش، الان ارزش داره یا نه.
- **محصول یا کسب‌وکار**: یه user story (`As a <end user>, I want <goal>, so that <reason>`) برای یه feature؛ چی اضافه می‌کنه، چرا، با چی ترکیب می‌شه، effort با S/M/L.

آخرش label نویسنده، تاریخ، و یه status (`open`، `later`، …) بیار. وقتی تصمیمش گرفته شد، تبدیل می‌شه به taskهایی با label اسم اون نفر، یا یه خط زیر *Rejected* با دلیلش.

### هرگز

- هیچ secret، token، password، email شخصی، یا hostname/IP خصوصی توی این فایل‌ها نباشه.
- label `user:<name>` نزن مگه اینکه اون نفر واقعاً گفته باشه. تاریخ رو ذکر کن، و وقتی معلومه tool رو هم.
- کپی طولانی از docهای دیگه نکن. لینکشون بده.

## The tracker

ترکر جواب می‌ده به «کجام، و قدم بعدی چیه؟» (DEV-3؛ جاش رو به `board.md` داد). `/wherewasi` نشون می‌ده چی داره ساخته می‌شه، چی منتظر چک یا جواب علیه و قدم بعدی چیه؛ `/update` همه‌ی taskهای باز رو بر اساس status لیست می‌کنه، جدیدترین update اول، همراه با PRهایی که باید چک بشن؛ `/test <task>` repo رو می‌بره روی branch اون task. حداکثر 5 task توی In Review منتظر می‌مونن.

## Flows

[`flows/`](../../flows/fa/replies.md) برای هر user journey در بین featureها یک صفحه دارد، با یک Mermaid diagram که edge caseهای مهم user story آن را در بر می‌گیرد، به‌همراه stepها و اینکه چطور کل journey را دستی امتحان کنید. Diagramها چیزی را که الان درست است توصیف می‌کنند: بخش‌های تغییرکرده با `:::changed` و بخش‌های جدید با `:::new` علامت‌گذاری می‌شوند (دور بعدی که یک diagram را ویرایش می‌کند، اول markهای قدیمی را پاک می‌کند).

## Reading copies (`fa/`)

وقتی reading copyها روشن هستند، هر صفحه (`developer/`، `flows/`، `user/`) یک کپی در folder زبانی کنارش دارد (مثلاً `developer/fa/`)، برای کسانی که آن زبان را راحت‌تر می‌خوانند. **English منبع حقیقت است:** هیچ‌وقت یک کپی را به‌عنوان source نخوانید، هیچ‌وقت یکی را دستی ویرایش نکنید، و در جست‌وجوها آن folderها را نادیده بگیرید. صفحه English را تغییر دهید و `intent_translate.py` را اجرا کنید؛ این script فقط کپی‌هایی را refresh می‌کند که صفحه Englishشان تغییر کرده و کپی‌هایی را که صفحه‌شان دیگر وجود ندارد حذف می‌کند.

- زبان و model یک‌بار برای هر machine تنظیم می‌شوند، در `~/.config/intent-system/settings.yml` (از repo `intent-system`). یک project می‌تواند آن‌ها را در front matter همین README override کند (`translate-to: none` کپی‌ها را خاموش می‌کند). `translate-with` یک list است که به ترتیب امتحان می‌شود، مثلاً `deepseek:deepseek-chat, xai:grok-4.7, copilot:auto`.
- کپی‌ها به زبان technical هستند: اصطلاحات technical به English می‌مانند.
- کپی outdated یک warning است، هیچ‌وقت failure نیست؛ نباید جلوی commit را بگیرد.

## Big changes

یک big change یک parent task است با sub-taskها، هرکدام روی branch و PR خودش، و هرکدام بعد از check شدن merge می‌شود (DEV-3).

## Staleness check

هر area file و flow page یک front matter دارد که آن را به codeی که توصیف می‌کند وصل می‌کند:

```yaml
covers:            # code paths, relative to the repo (or workspace) root
  - src-tauri/src/accounts.rs
verified: 2026-12-16   # last time an AI checked this file against that code
code-hash: 3f2a9c1b7e4d  # fingerprint of the covered code at that moment
```

`python3 scripts/intent_check.py` هر fingerprint را دوباره محاسبه می‌کند. وقتی code پوشش‌داده‌شده از زمان stamp تغییر کرده باشد (چه commit شده چه نه)، آن فایل را **STALE** گزارش می‌کند و commitهای مربوط را لیست می‌کند. همچنین linkهای گم‌شده، labelهای بی‌نام و IDهای تکراری را flag می‌کند، reading copyهایی را که نیاز به refresh دارند یا orphan شده‌اند لیست می‌کند (فقط به‌عنوان warning)، و labelها را می‌شمارد. `--brief` فقط مشکل‌ها و countها را نشان می‌دهد؛ `--covering <paths>` فایل‌هایی را لیست می‌کند که code تغییریافته را پوشش می‌دهند. برای درست کردن یک فایل stale، تغییرات لیست‌شده را بخوانید، فایل را update کنید، و بعد `--stamp`ش کنید.

یک نکته: fingerprint روی هر branchی که در repo checkout است گرفته می‌شود. اگر یک branch آزمایشی checkout باشد، فایل‌ها ممکن است stale نشان داده شوند حتی وقتی چیزی روی main line تغییر نکرده است.

آن را در شروع هر work session، قبل از release، و هر وقت کسی می‌پرسد «آیا intent به‌روز است؟» اجرا کنید.

## How this was set up

در 2026-12-27 با skill `intent` (نسخه v5.2.0) برای یک codebase موجود set up شد (DEV-3).

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
c09ad727e3
4f05d915d1
c93934962c
f1ef3538cf
eb707a766a
ee6e705a71
1121dc6ce0
f0df5d5128
d78c13fabc
b0e8657186
85c4fd2177
15c89cb825
f1ef3538cf
057603827b
763e118952
6ea0877d2b
7ae13e5982
2fad0e4fdb
6c094929d5
8e235eaec4
508393d945
eb26b02d33
82a2592a54
bb8434b528
76407bdad0
f228c9eb52
945522d274
0c3763b2a5
3a30d6f43f
fef6e6496f
be23a103f5
04bfbde6a6
ed5a88bd4b
35366fb144
036c06f360
f1ef3538cf
1bc0ad27f4
f1107b4e59
0fca8e217b
613aa83fd9
33eeb9cb0d
bb1d6f13e3
19073070c0
79fb382c60
613bb1676b
74631a7531
355a8b70f0
b7612305fd
268aac9e21
3349fc9399
e8fa156a78
29c28a8866
b8149b64d3
14a731a6dd
d4cc5b72c7
5cd4ef84d9
7af70ad4b2
cc0a97f699
471fdd836b
c6bcc7a0c3
d674fa27eb
2fcd959f4b
47fa393e4f
5df0eec785
3264389135
ecb3db5c3f
a7392a785f
f51a8b084d
1fa64865c3
b309bd2aa4
1943433f08
7334369a8b
e90a0bcf5f
6866e06119
be5a3f2c6b
4e724fa9e4
f88cb14b61
d6da90a4ca
495acb10ee
4c436e8693
fb766b8d1b
03ebc213bd
0f938fd2c4
2051e38b25
a4094d4f29
e0893acdd8
5d84d2fb8b
269a4109db
fea738f36e
d48ad8832d
2006f4ca91
75eeb06704
974552af64
35e5817d2b
dfd0dbef70
82460df12c
ffe0bc6d39
251e381122
87e6f5e436
fe9ed57071
c90dafdf02
-->
