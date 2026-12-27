---
covers:
  - mobile/android/
verified: 2026-12-27
code-hash: c8f592d8afde
---
# Android app

## Summary

A Kotlin app with one WebView profile per account: the accounts in a bottom bar, two at once stacked, reply
notifications and badges, always dark. Early build (Android 8 or later), installed by hand from an APK for now.

## Decisions

- **AND-1 · Native Kotlin with WebView profiles, not Tauri mobile.** Why: separate profiles per account need the platform's WebView profile API. — `ai:claude-code/opus-5.5` 2026-12-27
- **AND-2 · Always dark, also when the phone is in light mode.** — `user:ali` 2026-12-27

## History

- 2026-12-27 · Intent set up.
