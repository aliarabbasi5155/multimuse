---
source: ../bridge.md
source-hash: 434d61faa580
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [bridge.md](../bridge.md)

# Muse bridge

## خلاصه

یک اسکریپت کوچک که در هر صفحه Muse تزریق می‌شود (desktop و Android، دو نسخه هماهنگ نگه داشته می‌شوند). به app می‌گوید که حساب sign in است یا نه، پاسخ‌های جدید Muse را تشخیص می‌دهد، avatar خود حساب را mirror می‌کند، لینک‌های سایت‌های دیگر را در system browser باز می‌کند، sign-in page Muse را clean نگه می‌دارد، و به control API پاسخ می‌دهد. همه چیزهایی که MultiMuse درباره سایت Muse می‌داند در همین‌جا قرار دارد، پس وقتی Muse صفحه‌هایش را تغییر می‌دهد، همین‌جا خراب می‌شود.

## چطور کار می‌کند

<details><summary>فنی</summary>

- Signed in = message box چت وجود دارد؛ signed out = sign-in form Muse وجود دارد (`native-auth-access-pane`, که در همه زبان‌ها یکسان است)، یا صفحه می‌گوید "Log in or create an account".
- Sign-in page: یک style sheet همه چیز را جز logo Muse، form و legal links hide می‌کند، در حالی که form در advertising page Muse قرار می‌گیرد (`landing-hero-title`). فقط اگر form از pane taller باشد scroll انجام می‌شود.
- جواب‌ها: پیام‌ها `data-message-role="assistant"` و یک `data-message-id` یکتا دارند؛ جواب ۳ ثانیه بعد از ظاهر شدن خوانده می‌شود؛ پیام‌هایی که از قبل موقع باز شدن صفحه آنجا هستند، یا کلی پیام یک‌باره (چت دیگری باز شده)، history حساب می‌شوند.
- Avatar: ویدئو یا تصویر avatar صفحه، چند بار در ثانیه از طریق یک canvas کوچک کپی می‌شود.
- تلفن‌ها: وقتی صفحه از روی صفحه خارج می‌شود (`__mmPark`)، app به آن اطلاع می‌دهد؛ ویدیوی avatar آن pause می‌شود تا battery ذخیره شود. iPhone app از copy اپلیکیشن Android استفاده می‌کند.

</details>

## تصمیم‌ها

- **BRG-1 · تشخیص جواب از mark های `data-message-role` / `data-message-id` خود Muse استفاده می‌کند.** Why: با ثبات است و برای خود صفحه بوده؛ متن‌یابی با هر تغییر جمله‌بندی خراب می‌شود. — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-2 · دو نسخه bridge هماهنگ می‌مانند.** — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-3 · لینک‌هایی که از سایت‌های Meta بیرون می‌روند در مرورگر سیستم باز می‌شوند.** — `ai:claude-code/opus-5.5` 2026-12-26
- **BRG-4 · Sign-in page Muse به صورت clean نمایش داده می‌شود: logo، form، legal links، بدون scrolling.** چرا: Muse form را در یک advertising page ۷٬۰۰۰-point قرار می‌دهد. — `user:ali` 2026-12-29
- **BRG-5 · Cleaning فقط hide می‌کند، هرگز form را rebuild نمی‌کند، و فقط وقتی marks خود Muse وجود دارند.** چرا: sign-in نباید هرگز خراب شود؛ اگر Muse صفحه را تغییر دهد، همانطور که Muse ساخته است نمایش می‌دهد. legal links باقی می‌مانند، چون sign in به آن‌ها پذیرش می‌دهد. — `ai:claude-code/opus-5.6` 2026-12-29

## حواست باشد

- sign-up و login در Muse یک flow است (شماره موبایل یا email، بعد کد) در muse.ai؛ اپ سایت‌های Meta را داخل pane نگه می‌دارد، پس sign-up باید توی اپ کار کند (هنوز با حساب جدید امتحان نشده).

## تاریخچه

- 2026-12-29 · Clean sign-in page؛ signed-out accountها در همه زبان‌ها recognized می‌شوند ([#16](https://github.com/aliarabbasi5155/multimuse/issues/16)).
- 2026-12-27 · Intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
8ab19e061c
7f12c8c687
5b36b8e0c9
bbcd9dde6e
327862e046
fd481795d0
6d427fe324
98e77ee9a4
e306865993
bbd6ac4bb4
fb355bd0ad
32490a85df
759cc23682
ba6cf4b0df
87bbc0a943
87df9efdb8
674f6397db
d602a47b3e
3295767069
82084b6149
a30c47b84e
b83fb10911
-->
