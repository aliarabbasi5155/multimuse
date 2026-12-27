---
source: ../desktop.md
source-hash: d320137c723c
translated-with: deepseek:deepseek-chat
translated: 2026-12-27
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
- **DSK-5 · design تیره از Google Stitch: neutralهای نزدیک به مشکی، یک accent بنفش.** — `user:ali` 2026-12-27

## حواست باشد

- MultiMuse Dev را سالم نگه دار: automation نگه‌دارنده `GET /state` را می‌خواند و از `/eval`، `/select`، `/home` استفاده می‌کند.
- هرگز موقع تست full-screen screenshot نگیر؛ فقط پنجره app را capture کن.

## تاریخچه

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
34aa40257b
d602a47b3e
93e380d5a9
4576b2840a
82084b6149
b83fb10911
-->
