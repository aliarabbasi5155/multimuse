---
covers:
  - AGENTS.md
  - scripts/intent_check.py
  - scripts/intent_translate.py
  - scripts/intent_tasks.py
  - docs/intent/tracker.toml
verified: 2026-12-29
code-hash: a310bd58c9e3
---
# Dev workflow

## Summary

Who works on MultiMuse, with which tools, how it is built and checked, and how this documentation works. Rules
for the docs: [README.md](README.md).

## People

| Label | `git config user.name` | Role |
| --- | --- | --- |
| `ali` | Ali Abbasi | Owner, product lead |

## Decisions

- **DEV-1 · The intent rules apply.** One `AGENTS.md` (`CLAUDE.md` links to it) with only project specifics; the general rules come from the global `AGENTS.md` of the `intent-system` repo; decisions live in `docs/intent/` with who made them and why; approval is only explicit; English is the source, `fa/` copies are generated. — `user:ali` 2026-12-27
- **DEV-2 · Project mode `combined`.** Why: the maintainer's default; the AI picks the usual options and says why in a line, asks only the important questions. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **DEV-3 · Tasks in the GitHub project `aliarabbasi5155/7`, through `scripts/intent_tasks.py`.** The Linear project (team `PRJ`, project `MultiMuse`) exists, but Linear refused new issues (its plan's issue limit is reached), so Linear is off in `tracker.toml` until there is room. — `user:ali` 2026-12-27
- **DEV-4 · Two desktop builds.** The public app (`com.multimuse.desktop`, control API off by default) and "MultiMuse Dev" (`com.multimuse.dev`, control API on, its own accounts), which the maintainer's automation uses; Dev follows the current version. — `user:ali` 2026-12-27
- **DEV-5 · Branches `<type>/<number>-<slug>` from `main`; one PR per task; squash merge only on the maintainer's OK; branches are kept.** — `user:ali` 2026-12-17
- **DEV-6 · Checks before a commit:** `npm run build`, `cargo clippy -q -- -D warnings` (and `cargo test -q`) in `src-tauri`, `./gradlew assembleDebug` in `mobile/android`; on GitHub: the desktop app on Windows and Linux (DSK-7), the iPhone app (IOS-4). — `ai:claude-code/opus-5.5` 2026-12-27

## History

- 2026-12-29 · Windows, Linux and iPhone are opened and checked on GitHub.
- 2026-12-27 · Intent set up.
