---
covers:
  - src-tauri/src/bridge.js
  - mobile/android/app/src/main/assets/bridge.js
verified: 2026-12-29
code-hash: 5680ea8ab700
---
# Muse bridge

## Summary

A small script injected into every Muse page (desktop and Android, two copies kept in step). It tells the app
whether the account is signed in, notices new Muse replies, mirrors the account's own Muse avatar, opens links to
other sites in the system browser, keeps Muse's sign-in page clean, and answers the control API. Everything MultiMuse knows about Muse's site sits
here, so this is what breaks when Muse changes its pages.

## How it works

<details><summary>Technical</summary>

- Signed in = the chat's message box exists; signed out = Muse's sign-in form exists (`native-auth-access-pane`, the
  same in every language), or the page says "Log in or create an account".
- Sign-in page: a style sheet hides everything but Muse's logo, the form and the legal links while the form sits in
  Muse's advertising page (`landing-hero-title`). Nothing scrolls unless the form is taller than the pane.
- Replies: messages carry `data-message-role="assistant"` and a unique `data-message-id`; a reply is read 3 s after
  it appears; messages already there when a page opens, or many at once (another chat opened), are history.
- Avatar: the page's avatar video or picture, copied through a small canvas a few times a second.
- Phones: the app tells a page when it goes off screen (`__mmPark`); its avatar video pauses, to save the battery. The iPhone app uses the Android app's copy.

</details>

## Decisions

- **BRG-1 · Reply detection reads Muse's own `data-message-role` / `data-message-id` marks.** Why: stable, meant for the page itself; text matching would break with every wording change. — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-2 · The two bridge copies stay in step.** — `ai:claude-code/opus-5.5` 2026-12-27
- **BRG-3 · Links that leave Meta's sites open in the system browser.** — `ai:claude-code/opus-5.5` 2026-12-26
- **BRG-4 · Muse's sign-in page is shown clean: logo, form, legal links, no scrolling.** Why: Muse puts the form in a 7,000-point advertising page. — `user:ali` 2026-12-29
- **BRG-5 · Cleaning only hides, never rebuilds the form, and only while Muse's own marks are there.** Why: sign-in must never break; if Muse changes the page it shows as Muse made it. The legal links stay, since signing in accepts them. — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- Muse's sign-up and login are one flow (mobile number or email, then a code) on muse.ai; the app keeps Meta's
  sites inside the pane, so sign-up should work in the app (not yet tried with a new account).

## History

- 2026-12-29 · Clean sign-in page; signed-out accounts recognised in every language ([#16](https://github.com/aliarabbasi5155/multimuse/issues/16)).
- 2026-12-27 · Intent set up.
