---
source: ../bridge.md
source-hash: 45f1b07a4d40
translated-with: deepseek:deepseek-chat
translated: 2026-12-27
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [bridge.md](../bridge.md)

# Muse bridge

## خلاصه

یک اسکریپت کوچک که توی هر صفحه Muse تزریق می‌شود (desktop و Android، دو نسخه هماهنگ نگه داشته می‌شوند). به اپ می‌گوید که آیا حساب sign in است یا نه، جواب‌های جدید Muse را تشخیص می‌دهد، avatar خود Muse را از حساب mirror می‌کند، لینک‌های سایت‌های دیگر را در مرورگر سیستم باز می‌کند و به control API جواب می‌دهد. هر چیزی که MultiMuse درباره سایت Muse می‌داند همین‌جاست، پس وقتی Muse صفحه‌هایش را تغییر دهد، همین‌جا خراب می‌شود.

## چطور کار می‌کند

<details><summary>فنی</summary>

- Signed in = message box چت وجود دارد؛ signed out = صفحه می‌گوید "Log in or create an account".
- جواب‌ها: پیام‌ها `data-message-role="assistant"` و یک `data-message-id` یکتا دارند؛ جواب ۳ ثانیه بعد از ظاهر شدن خوانده می‌شود؛ پیام‌هایی که از قبل موقع باز شدن صفحه آنجا هستند، یا کلی پیام یک‌باره (چت دیگری باز شده)، history حساب می‌شوند.
- Avatar: ویدئو یا تصویر avatar صفحه، چند بار در ثانیه از طریق یک canvas کوچک کپی می‌شود.

</details>

## تصمیم‌ها

- **BRG-1 · تشخیص جواب از mark های `data-message-role` / `data-message-id` خود Muse استفاده می‌کند.** Why: با ثبات است و برای خود صفحه بوده؛ متن‌یابی با هر تغییر جمله‌بندی خراب می‌شود. — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-2 · دو نسخه bridge هماهنگ می‌مانند.** — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-3 · لینک‌هایی که از سایت‌های Meta بیرون می‌روند در مرورگر سیستم باز می‌شوند.** — `ai:claude-code/opus-5.5` 2026-12-26

## حواست باشد

- sign-up و login در Muse یک flow است (شماره موبایل یا email، بعد کد) در muse.ai؛ اپ سایت‌های Meta را داخل pane نگه می‌دارد، پس sign-up باید توی اپ کار کند (هنوز با حساب جدید امتحان نشده).

## تاریخچه

- 2026-12-27 · Intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
8ab19e061c
7f12c8c687
f7f6922c78
bbcd9dde6e
327862e046
eba8bc01d1
98e77ee9a4
e306865993
fb355bd0ad
32490a85df
759cc23682
ba6cf4b0df
87bbc0a943
d602a47b3e
3295767069
82084b6149
b83fb10911
-->
