---
source: ../android.md
source-hash: 6d3692424fcf
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [android.md](../android.md)

# اپ Android

## خلاصه

یک اپ Kotlin با یک WebView profile برای هر حساب: در هر pane یک bar (برای switch یا add روی نام tap کنید)، هم‌زمان دو تا، اعلان‌های reply و badge، فایل‌ها در Downloads ذخیره می‌شوند و همیشه dark. Android 8 یا بالاتر، نصب‌شده از یک APK.

## تصمیم‌ها

- **AND-1 · Kotlin نیتیو با WebView profileها، نه Tauri mobile.** دلیل: profileهای جدا برای هر حساب به WebView profile API خود پلتفرم نیاز دارند. — `ai:claude-code/opus-5.5` 2026-12-27
- **AND-2 · همیشه dark، حتی وقتی گوشی در light mode است.** — `user:ali` 2026-12-27
- **AND-3 · Back در صفحه Muse اول به عقب برمی‌گردد، بعد بدون closing تمام accountها، app را ترک می‌کند.** دلیل: closing باعث stop شدن همه accountها می‌شود؛ Android 16 به back call جدیدتر نیاز دارد. — `ai:claude-code/opus-5.6` 2026-12-29
- **AND-4 · دو تا هم‌زمان مثل iPhone (IOS-3): روی یک phone افقی یا tablet، کنار هم؛ موقع type کردن روی phone عمودی، فقط pane‌ای که در آن type می‌کنیم باقی می‌ماند.** ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **AND-5 · APKهای release با یک key اختصاصی امضا می‌شوند که به‌عنوان یک GitHub secret نگهداری می‌شود (`ANDROID_KEYSTORE`, `ANDROID_KEY_PASSWORD`); buildهای بدون آن از debug key استفاده می‌کنند.** دلیل: Android یک app را فقط وقتی update می‌کند که key یکسان بماند، و debug key فقط روی یک Mac وجود دارد. — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- تغییر signing key یا package name (rename به MuseDeck) یعنی یک بار uninstall و دوباره sign in کردن.
- Android ممکن است app را وقتی در background است ببندد؛ replyها فقط وقتی app اجرا می‌شود notice می‌شوند (سرور ما ندارد).

## تاریخچه

- 2026-12-29 · QA برای اولین version ([QA](https://github.com/aliarabbasi5155/multimuse/issues/17)).

- 2026-12-27 · intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
469a7f9867
7f12c8c687
ec5215a621
32490a85df
81bc98a33a
81fcf5499c
ec60dfad40
1e5d16e2fe
d5b4f817ec
d602a47b3e
3a696e2640
8b371ea838
82084b6149
f8ead3fefb
b83fb10911
-->
