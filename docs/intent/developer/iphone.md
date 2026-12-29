---
covers:
  - mobile/ios/
verified: 2026-12-29
code-hash: 67b8ba68e054
---
# iPhone app

## Summary

A native app for iPhone and iPad (iOS 17 or later) that works like the Android one: a bar on each pane, two accounts at
once, badges and reply notifications, always dark. Each account has its own WebKit profile, so sign-ins never mix. It
runs on the simulator; putting it on a real iPhone needs an Apple developer account (Q-PRD-2).

## User story

> As someone who uses several Muse accounts, I want them on my iPhone too, each staying signed in. — `user:ali` 2026-12-29

## How it works

- `Model.swift` the accounts and which are on screen; `MainViewController.swift` panes, menus, badges;
  `AccountPage.swift` one account's Muse page (links, downloads, calls, errors); `PaneBar.swift` the bar.
- The script in Muse's pages is the Android app's file (`mobile/android/app/src/main/assets/bridge.js`), run in a
  world of its own that Muse's page can't see.
- Pages not on screen are moved outside it, not hidden: iOS stops hidden pages, and their replies must be noticed.

## Decisions

- **IOS-1 · Native Swift, not Tauri mobile.** Why: separate profiles per account need WebKit's own profile API, as on Android (AND-1). — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-2 · iOS 17 or later.** Why: earlier versions can't keep a separate, lasting profile per account. — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-3 · Two at once: one above the other, side by side on an iPad or a phone on its side; while you type on an upright phone only the pane you type in stays.** — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-4 · Tested on a simulator, on GitHub.** Why: Ali has no iPhone (`user:ali` 2026-12-29); the UI tests need a Mac setting that asks for his password. Cost: Mac minutes count ten times on a private repo, so it runs only when the phone app changes. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- iOS pauses the app soon after you leave it: replies that arrive then show when you come back. Notifying at any time
  would need a server of ours, against PRD-3's "nothing leaves your device".
- The Xcode project is generated (`xcodegen generate` in `mobile/ios`), never edited or committed.

## History

- 2026-12-29 · First version ([iPhone app](https://github.com/aliarabbasi5155/multimuse/issues/7)).
