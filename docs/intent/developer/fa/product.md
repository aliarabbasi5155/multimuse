---
source: ../product.md
source-hash: 2fae572d33e4
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [product.md](../product.md)

# Product

## Summary

MultiMuse چندین Muse account (Meta's AI agent، https://muse.ai) را کنار هم، sign in شده در یک window نگه می‌دارد؛ هر کدام پروفایل مرورگر خودش را دارد و reply notification دارد، تا یک نفر بتواند هم‌زمان چند Muse را اجرا کند. Desktop app (macOS اول؛ Windows و Linux با CI build می‌شوند)، یک Android app، و یک iPhone app که منتظر یک Apple account است. Open source، مستقل و وابسته به Meta نیست. Stage: v0.2، هنوز published نشده؛ repo تا وقتی maintainer آن را public کند private است.

## User story

> من که چند اکانت Muse استفاده می‌کنم، می‌خواهم همه‌شان در یک window باشند، هر کدام signed in بماند، و وقتی هر کدام reply می‌دهد خبردار شوم، تا بتوانم چند Muse را بدون عوض کردن browser اجرا کنم. — `user:ali` 2026-12-26

## Decisions

- **PRD-1 · چند اکانت Muse در یک window، هر کدام در profile خودش؛ open source.** — `user:ali` 2026-12-26 (app)، 2026-12-27 (open source)
- **PRD-2 · لایسنس MIT.** چرا: رایج‌ترین لایسنس permissive برای appهایی مثل این. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **PRD-3 · مستقل است و همین را می‌گوید؛ هیچ personal data در repo نیست.** اکانت‌ها، sign-inها و اسم‌ها فقط در data folderهای app می‌مانند. — `user:ali` 2026-12-27
- **PRD-4 · اسم باید نشان دهد که app درباره Muse است: MuseDeck.** "MultiMuse" را appهای دیگری گرفته‌اند (یک creator app در iOS و Android، multimuse.com؛ یک سایت roleplay، multimuse.app)؛ هیچ appی به اسم MuseDeck وجود ندارد، فقط چند سایت کوچک این کلمه را استفاده می‌کنند. logo هم باید ارتباط با Muse را واضح نشان دهد، بدون استفاده از mark خود Meta. — `user:ali` 2026-12-27
- **PRD-5 · Platforms of the first version: macOS, Windows, Linux, Android and iPhone.** — `user:ali` 2026-12-29 (History: 2026-12-27 "iOS next")
- **PRD-6 · وب‌سایت از GitHub Pages زیر اکانت maintainer شروع می‌شود، با یک email معمولی؛ domain فقط وقتی لازم شد.** — `approved:ali` 2026-12-27

## Open questions

- **Q-PRD-2 · عضویت Apple developer (سالانه ۹۹ دلار).** دانلودهای notarized (بدون هشدار "unidentified developer") و notification کامل macOS (که حتی وقتی app جلوی صفحه است هم نشان داده می‌شود و قابل کلیک است) می‌دهد. بدون آن، app با notificationهای قدیمی‌تر کار می‌کند. — `ai:claude-code/opus-5.5` 2026-12-27

## History

- 2026-12-29 · iPhone به Platforms این first version اضافه می‌شود.
- 2026-12-27 · Intent تنظیم شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
b6e77b3a80
7f12c8c687
9366ffa2ba
56cff30eed
bdefc5a8c6
32490a85df
451c810f7e
6550f54518
43aaebd8e6
fc5062fdd2
bd807d3a70
1c9f5a3c53
49f7c7700a
e05a523092
82084b6149
e56d5322ce
b83fb10911
-->
