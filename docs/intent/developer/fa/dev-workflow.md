---
source: ../dev-workflow.md
source-hash: 3a83db4f2cc3
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [dev-workflow.md](../dev-workflow.md)

# Dev workflow

## خلاصه

چه کسانی روی MultiMuse کار می‌کنند، با چه ابزارهایی، چطور build و check می‌شود، و این documentation چطور کار می‌کند. قوانین docs: [README.md](README.md).

## افراد

| Label | `git config user.name` | نقش |
| --- | --- | --- |
| `ali` | Ali Abbasi | Owner، product lead |

## تصمیم‌ها

- **DEV-1 · قوانین intent اعمال می‌شوند.** یک `AGENTS.md` (که `CLAUDE.md` به آن link می‌دهد) فقط با جزئیات مخصوص پروژه؛ قوانین کلی از `AGENTS.md` سراسری در repo `intent-system` می‌آیند؛ تصمیم‌ها در `docs/intent/` هستند همراه با اینکه چه کسی گرفته و چرا؛ approval فقط صریح است؛ انگلیسی منبع است و کپی‌های `fa/` تولید می‌شوند. — `user:ali` 2026-12-27
- **DEV-2 · حالت پروژه `combined`.** چرا: default نگهدارنده؛ AI گزینه‌های معمول را انتخاب می‌کند و دلیلش را در یک خط می‌گوید، و فقط سوال‌های مهم را می‌پرسد. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **DEV-3 · taskها در GitHub project `aliarabbasi5155/7`، از طریق `scripts/intent_tasks.py`.** پروژه Linear (team `PRJ`، project `MultiMuse`) وجود دارد، اما Linear issueهای جدید را رد کرد (محدودیت issue در plan آن پر شده)، پس Linear در `tracker.toml` خاموش است تا جا باز شود. — `user:ali` 2026-12-27
- **DEV-4 · دو build دسکتاپ.** اپ عمومی (`com.multimuse.desktop`، control API به‌طور پیش‌فرض خاموش) و «MultiMuse Dev» (`com.multimuse.dev`، control API روشن، accountهای جداگانه خودش)، که automation نگهدارنده از آن استفاده می‌کند؛ Dev نسخه فعلی را دنبال می‌کند. — `user:ali` 2026-12-27
- **DEV-5 · branchها به شکل `<type>/<number>-<slug>` از `main`؛ یک PR برای هر task؛ squash merge فقط با OK نگهدارنده؛ branchها نگه داشته می‌شوند.** — `user:ali` 2026-12-17
- **DEV-6 · checkها قبل از commit:** `npm run build`، `cargo clippy -q -- -D warnings` (و `cargo test -q`) در `src-tauri`، `./gradlew assembleDebug` در `mobile/android`؛ در GitHub: desktop app در Windows و Linux (DSK-7)، iPhone app (IOS-4). — `ai:claude-code/opus-5.5` 2026-12-27

## تاریخچه

- 2026-12-29 · Windows، Linux و iPhone در GitHub باز و check شدند.
- 2026-12-27 · intent راه‌اندازی شد.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
29bd6c0e2e
7f12c8c687
b4b5a16bca
07d588729c
2aa87e04bb
f1ef3538cf
9db8ea395e
32490a85df
16eb025eaa
6cbe8f8190
2c7bee4ee6
88faf42df9
b7a1bd190a
99da13c708
82084b6149
0a8e16d063
b83fb10911
-->
