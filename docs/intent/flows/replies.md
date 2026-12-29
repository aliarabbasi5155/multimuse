---
covers:
  - src-tauri/src/bridge.js
  - src-tauri/src/accounts.rs
verified: 2026-12-29
code-hash: fa8b2bb06f3b
---
# A Muse replies in an account you aren't looking at

```mermaid
flowchart LR
  A[Muse page of account B] -->|new reply marked assistant| B[bridge.js waits 3 s]
  B -->|report reply| C{B on screen and window in use?}
  C -->|yes| D[nothing: you see it]
  C -->|no| E[unread +1, Dock badge]
  E --> F{notifications on?}
  F -->|yes| G[system notification with the first words]
  F -->|no| H[badge only]
```

## Steps

1. You work in account A; account B's Muse finishes a task and answers.
2. B's page reports the reply; the app counts it as unread unless B is on screen while you use the window.
3. The rail and the Dock show the count; a notification shows the first words (Settings can hide them).

## Try it

Ask a Muse something, switch to another app at once, and wait for its answer: a notification and a Dock badge.
Edge case: with the window covered for a long time, replies show when you come back.
