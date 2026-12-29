---
source: ../desktop.md
source-hash: fede59175397
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [desktop.md](../desktop.md)

# اپلیکیشن Desktop

## خلاصه

یک پنجره Tauri 2: یک rail حساب در سمت چپ و یک یا چند pane که هر کدام صفحه Muse یک حساب را با یک bar بالای آن نشان می‌دهد. هر حساب یک web view با profile مرور مستقل خودش است، پس هر کدام جداگانه sign in می‌ماند. حساب‌هایی که روی screen نیستند به کار خود ادامه می‌دهند و وقتی Muse آن‌ها پاسخ می‌دهد، notification و Dock badge می‌فرستند. Settings شامل notifications و یک control API محلی برای scripts است (در build عمومی خاموش است).

## User story

> به عنوان کاربر Muse با چند حساب، می‌خواهم با یک کلیک بین آن‌ها جابه‌جا شوم یا چند تا را همزمان ببینم، و وقتی یکی پاسخ می‌دهد خبردار شوم، تا هیچ‌کدام از Museهایم بی‌آنکه متوجه شوم منتظر من نماند. — `user:ali` 2026-12-26

## چطور کار می‌کند

<details><summary>فنی</summary>

- `lib.rs`: پنجره، menu و shortcuts، و یک heartbeat سه‌ثانیه‌ای که checkهای هر صفحه را اجرا می‌کند (timerهای خود صفحه وقتی پنجره پوشیده است throttle می‌شوند).
- `accounts.rs`: حساب‌ها (`accounts.json`)، web viewهایشان، paneها و layoutها (`layout.json`)، unread countها، avatarهای live، و commandهای صفحه(های) خودمان.
- `control.rs`: control API روی 127.0.0.1 با یک token file؛ `settings.rs`: `settings.json`.
- صفحه‌های ما می‌توانند همه commandها را call کنند؛ صفحه‌های Muse فقط `report` را (`capabilities/`).

</details>

## تصمیم‌ها

- **DSK-1 · حساب‌های خارج از screen بیرون از پنجره park می‌شوند، نه hidden.** چرا: WebKit اجرای صفحه‌های hidden را متوقف می‌کند؛ صفحه‌های parkشده به کار ادامه می‌دهند، پس پاسخ‌ها دیده می‌شوند. — `ai:claude-code/opus-5.5` 2026-12-26
- **DSK-2 · صفحه‌های خود Muse فقط می‌توانند `report` را call کنند.** چرا: آن‌ها یک website هستند؛ نباید app را کنترل کنند. — `ai:claude-code/opus-5.5` 2026-12-26
- **DSK-3 · control API در build عمومی خاموش است، در MultiMuse Dev روشن.** — `user:ali` 2026-12-27
- **DSK-4 · app از macOS microphone و camera را درخواست می‌کند.** چرا: بدون آن voice callهای Muse بی‌صدا fail می‌شدند. — `ai:claude-code/opus-5.5` 2026-12-27
- **DSK-6 · Dark در همه‌ی systemها، حتی وقتی computer در light mode است.** چرا: صفحه‌های Muse از window پیروی می‌کنند؛ صفحه‌های light در window تاریک ما خراب به نظر می‌رسیدند و phoneها همیشه dark هستند (AND-2). ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-7 · Windows و Linux روی GitHub test می‌شوند: `scripts/smoke.mjs` app واقعی را آنجا باز می‌کند، main journeyها را check می‌کند و screenshotها را نگه می‌دارد.** چرا: از virtual machine روی Mac علی سبک‌تر است و در هر change دوباره اجرا می‌شود. گزینه دیگر: VMware به صورت hand by hand. هزینه: حدود 10 دقیقه GitHub time برای هر change از desktop app. — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-5 · design تیره از Google Stitch: neutralهای نزدیک به مشکی، یک accent بنفش.** — `user:ali` 2026-12-27

- **DSK-8 · فایل‌هایی که یک Muse page ارائه می‌کند به پوشه Downloads می‌روند و یک notification نمایش داده می‌شود.** قبلاً در Mac هیچ اتفاقی نمی‌افتاد. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-9 · اگر بدون internet شروع شود، pane این موضوع را نشان می‌دهد و هر 15 ثانیه یک بار retry می‌کند.** دلیل: تا زمانی که Muse home را نمی‌زدید، خالی می‌ماند. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29

## حواست باشد

- MultiMuse Dev را سالم نگه دار: automation نگه‌دارنده `GET /state` را می‌خواند و از `/eval`، `/select`، `/home` استفاده می‌کند.
- Linux: menu bar داخل window قرار دارد و height آن بخشی از window size است؛ صفحه‌های area باقیمانده را اشغال می‌کنند (`menu_height`). menu باید قبل از اضافه شدن pageها وجود داشته باشد، وگرنه page ما بیش از حد بالا draw می‌شود.
- page ما زیر pageهای Muse قرار دارد: هر چیزی که هنوز نمایش می‌دهد در gapهای بین paneها دیده می‌شود.
- هرگز موقع تست full-screen screenshot نگیر؛ فقط پنجره app را capture کن.

## تاریخچه

- 2026-12-29 · QA نسخه اول ([QA](https://github.com/aliarabbasi5155/multimuse/issues/17)).
- 2026-12-29 · اولین runهای واقعی روی Windows و Linux؛ آنچه نشان دادند fix شده‌اند ([Windows and Linux](https://github.com/aliarabbasi5155/multimuse/issues/18)).
- 2026-12-27 · intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
e99d06c8b9
7f12c8c687
2c78d49f6b
56cff30eed
6ac73f9c1d
bbcd9dde6e
327862e046
5c9c522c3a
54603982b9
f6e107504e
aecc104247
fb355bd0ad
32490a85df
8a24954cd9
1bfd636334
38f0daa719
b19fb4f2c7
4de52aacbd
b0063ca25d
34aa40257b
86fcff43a8
55c51a508c
d602a47b3e
93e380d5a9
d16a169b1a
a9637873ae
4576b2840a
82084b6149
f8ead3fefb
40ced16ca7
b83fb10911
-->
