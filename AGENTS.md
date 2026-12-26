# MultiMuse

General rules: the global `AGENTS.md` (`~/.claude/CLAUDE.md`). This file adds this project's specifics.

- **What:** a desktop (later mobile) app that runs several Muse accounts (Meta's AI agent, https://muse.ai) in one window, each in its own web-view profile. Later: our own rendering of the chats on top of the web app.
- **Layout:** `src/` the sidebar (TypeScript, Vite), `src-tauri/src/lib.rs` the window, accounts and control API, `src-tauri/src/bridge.js` the script injected into every Muse page, `src-tauri/capabilities/` what each page may call (Muse pages: only `report`).
- **Local addresses:** control API 127.0.0.1:8160, Vite dev server 127.0.0.1:8161. Registry: `~/Repos/LocalCaddy/ports.toml`.
- **Checks before a commit:** `npm run build` (typecheck + build), `cd src-tauri && cargo clippy -q`.
- **Careful:** account emails and sign-ins live only in the app's folders on this Mac, never in the repo. Muse pages are hidden when not on screen (and when the window is covered), so they stop drawing then; read them through the control API with that in mind.
