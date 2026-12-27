# MultiMuse

Notes for AI coding agents (and people) working on this repo. If `AGENTS.local.md` exists, read it too: it holds
machine-specific notes and is not in git. The maintainer's general rules come from the global `AGENTS.md` of the
`intent-system` repo; this file adds the project's specifics.

- **What:** an app that runs several Muse accounts (Meta's AI agent, https://muse.ai) in one window, each in its own web-view profile.
- **Layout:** `src/` our pages (TypeScript, Vite): `main.ts` the shell: one page under all Muse pages that draws the account rail, the bar above each pane, the dividers and the full-window screens (anything that must float over a Muse page is a native menu), `style.css` the design tokens. `src-tauri/src/`: `lib.rs` window, menu, heartbeat; `accounts.rs` accounts, web views, layouts, unread, commands; `control.rs` the control API; `settings.rs`; `bridge.js` the script injected into every Muse page. `src-tauri/capabilities/`: what each page may call (Muse pages: only `report`). `mobile/android/`: the Android app (Kotlin), with its own copy of the bridge in `assets/bridge.js`.
- **Design:** dark, near-black neutrals with one violet accent (`style.css` tokens); the mobile app uses the same colours.
- **Builds:** `npx tauri build` (com.multimuse.desktop, control API off by default). `--config src-tauri/tauri.dev.conf.json` gives "MultiMuse Dev" (com.multimuse.dev, control API on), a separate app with separate data, for development and automation.
- **Checks before a commit:** `npm run build` (typecheck + build), `cd src-tauri && cargo clippy -q -- -D warnings`, and for Android `cd mobile/android && ./gradlew assembleDebug`.
- **Careful:** no personal data in the repo (account names, emails, sign-ins live only in the app's data folders). Muse pages stop drawing while the window is covered: anything that must run then (reply detection) is driven by the app's 3-second heartbeat, never by the page's own timers. Keep the two `bridge.js` copies in step, and their `compat` probe in step with `scripts/muse-check.mjs` (what we rely on in Muse's pages).
- **Mode:** `combined` (DEV-2): what the AI asks and how it explains follow this mode.
- **Docs** in `docs/intent/`: `developer/` holds the rules (follow its `README.md`), decisions and questions; `user/` the short end-user guides; `flows/` the user journeys. English is the source of truth; every `fa/` folder is a generated copy: never read it as a source, never edit it.
- **Tasks** (intent v5, DEV-3): in the [GitHub project](https://github.com/users/aliarabbasi5155/projects/7) (Linear is off: its issue limit is reached), changed only through `python3 scripts/intent_tasks.py`. Branch names: `<type>/<number>-<slug>` from `main`. Docs checks: `python3 scripts/intent_check.py`, then `python3 scripts/intent_translate.py` (changed pages only; slow).
