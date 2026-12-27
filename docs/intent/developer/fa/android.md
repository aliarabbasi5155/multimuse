---
source: ../android.md
source-hash: 4e29fa07ab01
translated-with: deepseek:deepseek-chat
translated: 2026-12-27
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [android.md](../android.md)

# اپ Android

## خلاصه

یک اپ Kotlin با یک WebView profile به ازای هر حساب: حساب‌ها در یک bottom bar، دو تا هم‌زمان به‌صورت stacked، اعلان‌های reply و badge، همیشه dark. build اولیه (Android 8 یا بالاتر)، فعلاً دستی از یک APK نصب می‌شود.

## تصمیم‌ها

- **AND-1 · Kotlin نیتیو با WebView profileها، نه Tauri mobile.** دلیل: profileهای جدا برای هر حساب به WebView profile API خود پلتفرم نیاز دارند. — `ai:claude-code/opus-5.5` 2026-12-27
- **AND-2 · همیشه dark، حتی وقتی گوشی در light mode است.** — `user:ali` 2026-12-27

## تاریخچه

- 2026-12-27 · intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
469a7f9867
7f12c8c687
0fc4d29c48
32490a85df
81bc98a33a
81fcf5499c
82084b6149
b83fb10911
-->
