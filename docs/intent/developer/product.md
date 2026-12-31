---
covers: []
verified: 2026-12-31
code-hash: e3b0c44298fc
---
# Product

## Summary

MultiMuse keeps several Muse accounts (Meta's AI agent, https://muse.ai) signed in side by side in one window, each
in its own browsing profile, with reply notifications, so one person can run many Muses at once. Desktop app
(macOS first; Windows and Linux), an Android app, and an iPhone app built from source. Open source, independent,
not affiliated with Meta. Stage: v0.2.0, published on GitHub on 2026-12-30.

## User story

> As someone who uses several Muse accounts, I want them all in one window, each staying signed in, and to hear
> when any of them replies, so that I can keep many Muses working without switching browsers. — `user:ali` 2026-12-26

## Decisions

- **PRD-1 · Several Muse accounts in one window, each in its own profile; open source.** — `user:ali` 2026-12-26 (app), 2026-12-27 (open source)
- **PRD-2 · Licence MIT.** Why: the most common permissive licence for apps like this. — `ai:claude-code/opus-5.5` 2026-12-27 · Default
- **PRD-3 · Independent and says so; no personal data in the repo.** Accounts, sign-ins and names live only in the app's data folders. — `user:ali` 2026-12-27
- **PRD-4 · The name must show that the app is about Muse: MuseDeck.** "MultiMuse" is taken by other apps (a creator app on iOS and Android, multimuse.com; a roleplay site, multimuse.app); no app is called MuseDeck, a few small sites use the word. The logo must also make the link to Muse clear, without Meta's own mark. — `user:ali` 2026-12-27 · *superseded by PRD-7*
- **PRD-5 · Platforms of the first version: macOS, Windows, Linux, Android and iPhone.** — `user:ali` 2026-12-29 (History: 2026-12-27 "iOS next")
- **PRD-6 · The website starts on GitHub Pages under the maintainer's account, with an ordinary email; a domain only when needed.** — `approved:ali` 2026-12-27
- **PRD-7 · The name stays MultiMuse.** MuseDeck turned out to be used by other multi-account Muse tools. MultiMuse is not unique either (the apps in PRD-4, and a few tiny repos, some of them multi-account Muse tools), but the code and package names already use it. The logo must still make the link to Muse clear, without Meta's own mark. — `ai:claude-code/sonnet-5.6` 2026-12-29 · Default (Ali suggested it) · *the logo sentence is superseded by PRD-10*
- **PRD-8 · The first version goes out on GitHub only, as open source; no app stores for now.** — `user:ali` 2026-12-29
- **PRD-9 · No feature race with other Muse tools; the app stays small, light and easy to use.** — `user:ali` 2026-12-29
- **PRD-10 · The icon is Ali's picture: a Muse with headphones behind three glass windows, with a blue wave.** Source `design/icon-art.png`. It uses Meta's character and a wave like Meta's mark, so Meta could ask to have it removed. — `user:ali` 2026-12-31

## Open questions

- **Q-PRD-2 · Apple developer membership ($99 a year).** Gives notarized downloads (no "unidentified developer"
  warning) and full macOS notifications (shown also while the app is in front, clickable). Without it the app works,
  with the older notifications. — `ai:claude-code/opus-5.5` 2026-12-27

## History

- 2026-12-31 · New icon on every platform, from Ali's picture.
- 2026-12-30 · Published: public repo and release 0.2.0; the README pictures show Muse's real look, with the phone.
- 2026-12-29 · Name stays MultiMuse; GitHub only; README, screenshots and llms.txt for the public repo.
- 2026-12-29 · The iPhone joins the first version's platforms.
- 2026-12-27 · Intent set up.
