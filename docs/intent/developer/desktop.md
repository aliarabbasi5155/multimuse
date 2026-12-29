---
covers:
  - src/
  - src-tauri/src/lib.rs
  - src-tauri/src/accounts.rs
  - src-tauri/src/control.rs
  - src-tauri/src/settings.rs
  - src-tauri/tauri.conf.json
  - src-tauri/capabilities/
verified: 2026-12-29
code-hash: 6760683f289e
---
# Desktop app

## Summary

A Tauri 2 window: an account rail on the left and one or more panes, each showing one account's Muse page with a
bar above it. Every account is a web view with its own browsing profile, so each stays signed in on its own.
Accounts not on screen keep running and bring a notification and a Dock badge when their Muse replies. Settings
cover notifications and a local control API for scripts (off in the public build).

## User story

> As a Muse user with several accounts, I want to switch between them in one click or see several at once, and be
> told when one replies, so that none of my Muses waits on me unnoticed. — `user:ali` 2026-12-26

## How it works

<details><summary>Technical</summary>

- `lib.rs`: the window, menu and shortcuts, and a 3-second heartbeat that runs each page's checks (a page's own
  timers are throttled while the window is covered).
- `accounts.rs`: accounts (`accounts.json`), their web views, the panes and layouts (`layout.json`), unread
  counts, live avatars, the commands of our own page(s).
- `control.rs`: the control API on 127.0.0.1 with a token file; `settings.rs`: `settings.json`.
- Our pages may call every command; Muse's pages only `report` (`capabilities/`).

</details>

## Decisions

- **DSK-1 · Accounts off screen are parked outside the window, not hidden.** Why: WebKit stops running hidden pages; parked ones keep running, so replies are noticed. — `ai:claude-code/opus-5.5` 2026-12-26
- **DSK-2 · Muse's own pages may call only `report`.** Why: they are a website; they must not drive the app. — `ai:claude-code/opus-5.5` 2026-12-26
- **DSK-3 · The control API is off in the public build, on in MultiMuse Dev.** — `user:ali` 2026-12-27
- **DSK-4 · The app asks macOS for the microphone and camera.** Why: Muse's voice calls failed silently without it. — `ai:claude-code/opus-5.5` 2026-12-27
- **DSK-6 · Dark on every system, also when the computer is in light mode.** Why: Muse's pages follow the window; light pages in our dark window looked broken, and the phones are always dark (AND-2). ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-7 · Windows and Linux are tested on GitHub: `scripts/smoke.mjs` opens the real app there, checks the main journeys and keeps screenshots.** Why: lighter than a virtual machine on Ali's Mac, and it runs again at every change. Other option: VMware by hand. Cost: about 10 minutes of GitHub time per change of the desktop app. — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-5 · Dark design from Google Stitch: near-black neutrals, one violet accent.** — `user:ali` 2026-12-27

- **DSK-8 · Files a Muse page offers go to the Downloads folder, with a notification.** Before, nothing happened on the Mac. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **DSK-9 · Started without internet, the pane says so and tries again every 15 seconds.** Why: it stayed empty until you pressed Muse home. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- Keep MultiMuse Dev working: the maintainer's automation reads `GET /state` and uses `/eval`, `/select`, `/home`.
- Linux: the menu bar lies inside the window and its height is part of the window's size; the pages' area is what is
  left (`menu_height`). The menu must be there before the pages are added, else our page is drawn too high.
- Our page lies under the Muse pages: whatever it still shows is visible in the gaps between panes.
- Never take full-screen screenshots while testing; capture only the app's window.

## History

- 2026-12-29 · QA for the first version ([QA](https://github.com/aliarabbasi5155/multimuse/issues/17)).
- 2026-12-29 · First real runs on Windows and Linux; what they showed is fixed ([Windows and Linux](https://github.com/aliarabbasi5155/multimuse/issues/18)).
- 2026-12-27 · Intent set up.
