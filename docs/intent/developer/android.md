---
covers:
  - mobile/android/
verified: 2026-12-29
code-hash: 51e0208af7c8
---
# Android app

## Summary

A Kotlin app with one WebView profile per account: a bar on each pane (tap the name to switch or add), two at once,
reply notifications and badges, files saved to Downloads, always dark. Android 8 or later, installed from an APK.

## Decisions

- **AND-1 · Native Kotlin with WebView profiles, not Tauri mobile.** Why: separate profiles per account need the platform's WebView profile API. — `ai:claude-code/opus-5.5` 2026-12-27
- **AND-2 · Always dark, also when the phone is in light mode.** — `user:ali` 2026-12-27
- **AND-3 · Back goes back in Muse's page, then leaves the app without closing it.** Why: closing would stop every account; Android 16 needs its newer back call. — `ai:claude-code/opus-5.6` 2026-12-29
- **AND-4 · Two at once like on the iPhone (IOS-3): side by side on a phone on its side or a tablet; while you type on an upright phone only the pane you type in stays.** ✳️ — `ai:claude-code/opus-5.6` 2026-12-29
- **AND-5 · Released APKs are signed with a key of our own, kept as a GitHub secret (`ANDROID_KEYSTORE`, `ANDROID_KEY_PASSWORD`); builds without it use the debug key.** Why: Android updates an app only when the key stays the same, and the debug key exists only on one Mac. — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- Changing the signing key or the package name (the rename to MuseDeck) means uninstalling and signing in again, once.
- Android may end the app when it is in the background; replies are noticed only while it runs (no server of ours).

## History

- 2026-12-29 · QA for the first version ([QA](https://github.com/aliarabbasi5155/multimuse/issues/17)).

- 2026-12-27 · Intent set up.
