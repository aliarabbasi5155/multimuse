---
covers: []
verified: 2026-12-27
code-hash: e3b0c44298fc
---
# Product

## Summary

MultiMuse keeps several Muse accounts (Meta's AI agent, https://muse.ai) signed in side by side in one window, each
in its own browsing profile, with reply notifications, so one person can run many Muses at once. Desktop app
(macOS first; Windows and Linux built by CI) and a first Android app; iOS comes next. Open source, independent,
not affiliated with Meta. Stage: v0.2, not published yet; the repo is private until the maintainer makes it public.

## User story

> As someone who uses several Muse accounts, I want them all in one window, each staying signed in, and to hear
> when any of them replies, so that I can keep many Muses working without switching browsers. — `user:ali` 2026-12-26

## Decisions

- **PRD-1 · Several Muse accounts in one window, each in its own profile; open source.** — `user:ali` 2026-12-26 (app), 2026-12-27 (open source)
- **PRD-2 · Licence MIT.** Why: the most common permissive licence for apps like this. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **PRD-3 · Independent and says so; no personal data in the repo.** Accounts, sign-ins and names live only in the app's data folders. — `user:ali` 2026-12-27
- **PRD-4 · The name must show that the app is about Muse.** "MultiMuse" is taken by other apps (a creator app on iOS and Android, multimuse.com; a roleplay site, multimuse.app), so a new name is needed before publishing (Q-PRD-1). — `user:ali` 2026-12-27
- **PRD-5 · Platforms: macOS, Windows, Linux, Android; iOS next.** — `user:ali` 2026-12-27
- **PRD-6 · The website starts on GitHub Pages under the maintainer's account, with an ordinary email; a domain only when needed.** — `approved:ali` 2026-12-27

## Open questions

- **Q-PRD-1 · The new name.** It must say "Muse" (PRD-4) and differ from existing apps. Including "Muse" carries
  some trademark risk with Meta (its brand rules ask third parties not to use its marks in app names) and app
  stores may reject such a name; a clear "not affiliated" line and an own logo lower it. Suggestion: a short
  coined name with Muse in it, checked against the app stores first. — `ai:claude-code/opus-5.5` 2026-12-27
- **Q-PRD-2 · Apple developer membership ($99 a year).** Gives notarized downloads (no "unidentified developer"
  warning) and full macOS notifications (shown also while the app is in front, clickable). Without it the app works,
  with the older notifications. — `ai:claude-code/opus-5.5` 2026-12-27

## History

- 2026-12-27 · Intent set up.
