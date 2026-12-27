---
source: ../product.md
source-hash: eed8d9aab96e
translated-with: deepseek:deepseek-chat
translated: 2026-12-27
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [product.md](../product.md)

# Product

## Summary

MultiMuse چندین اکانت Muse (AI agent متای، https://muse.ai) را کنار هم در یک window signed in نگه می‌دارد، هر کدام در browsing profile خودش، با reply notification، تا یک نفر بتواند هم‌زمان چند Muse را اجرا کند. Desktop app (اول macOS؛ Windows و Linux با CI build می‌شوند) و اولین Android app؛ iOS بعدی است. Open source، مستقل، وابسته به Meta نیست. مرحله: v0.2، هنوز publish نشده؛ repo تا وقتی maintainer آن را public کند private است.

## User story

> من که چند اکانت Muse استفاده می‌کنم، می‌خواهم همه‌شان در یک window باشند، هر کدام signed in بماند، و وقتی هر کدام reply می‌دهد خبردار شوم، تا بتوانم چند Muse را بدون عوض کردن browser اجرا کنم. — `user:ali` 2026-12-26

## Decisions

- **PRD-1 · چند اکانت Muse در یک window، هر کدام در profile خودش؛ open source.** — `user:ali` 2026-12-26 (app)، 2026-12-27 (open source)
- **PRD-2 · لایسنس MIT.** چرا: رایج‌ترین لایسنس permissive برای appهایی مثل این. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **PRD-3 · مستقل است و همین را می‌گوید؛ هیچ personal data در repo نیست.** اکانت‌ها، sign-inها و اسم‌ها فقط در data folderهای app می‌مانند. — `user:ali` 2026-12-27
- **PRD-4 · اسم باید نشان دهد که app درباره Muse است.** "MultiMuse" را appهای دیگری گرفته‌اند (یک creator app در iOS و Android، multimuse.com؛ یک سایت roleplay، multimuse.app)، پس قبل از publish یک اسم جدید لازم است (Q-PRD-1). — `user:ali` 2026-12-27
- **PRD-5 · پلتفرم‌ها: macOS، Windows، Linux، Android؛ بعدی iOS.** — `user:ali` 2026-12-27
- **PRD-6 · وب‌سایت از GitHub Pages زیر اکانت maintainer شروع می‌شود، با یک email معمولی؛ domain فقط وقتی لازم شد.** — `approved:ali` 2026-12-27

## Open questions

- **Q-PRD-1 · اسم جدید.** باید "Muse" داشته باشد (PRD-4) و با appهای موجود فرق کند. داشتن "Muse" کمی ریسک trademark با Meta دارد (قوانین برندش از third partyها می‌خواهد markهایش را در اسم appها استفاده نکنند) و app storeها ممکن است چنین اسمی را reject کنند؛ یک خط واضح "not affiliated" و logo خودمان این ریسک را کم می‌کند. پیشنهاد: یک اسم کوتاه coined با Muse در آن، که اول در app storeها چک شود. — `ai:claude-code/opus-5.5` 2026-12-27
- **Q-PRD-2 · عضویت Apple developer (سالانه ۹۹ دلار).** دانلودهای notarized (بدون هشدار "unidentified developer") و notification کامل macOS (که حتی وقتی app جلوی صفحه است هم نشان داده می‌شود و قابل کلیک است) می‌دهد. بدون آن، app با notificationهای قدیمی‌تر کار می‌کند. — `ai:claude-code/opus-5.5` 2026-12-27

## History

- 2026-12-27 · Intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
b6e77b3a80
7f12c8c687
e64a676187
56cff30eed
bdefc5a8c6
32490a85df
451c810f7e
6550f54518
43aaebd8e6
e4dd763c9c
f646ed99fe
1c9f5a3c53
49f7c7700a
e5c544fab4
e05a523092
82084b6149
b83fb10911
-->
