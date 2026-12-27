# MultiMuse

General rules: the global `AGENTS.md` (`~/.claude/CLAUDE.md`). This file adds this project's specifics.

- **What:** a desktop (later mobile) app that runs several Muse accounts (Meta's AI agent, https://muse.ai) in one window, each in its own web-view profile. Later: our own rendering of the chats on top of the web app.
- **Layout:** `src/` our pages (TypeScript, Vite): `main.ts` the account rail and full-window screens, `bar.ts` the bar above an account, `style.css` the Stitch design tokens. `src-tauri/src/`: `lib.rs` window, menu, heartbeat; `accounts.rs` accounts, web views, layout, unread, commands; `control.rs` the control API; `settings.rs`; `bridge.js` the script injected into every Muse page. `src-tauri/capabilities/`: what each page may call (Muse pages: only `report`).
- **Design:** Google Stitch project "MultiMuse" (id 12216136438420810394): its design system is the source of `style.css`.
- **Builds:** public `npx tauri build` (com.multimuse.desktop, control API off); our own `--config src-tauri/tauri.dev.conf.json` → "MultiMuse Dev" (com.multimuse.dev, control API on 8160, used by Japply's dev script). Keep MultiMuse Dev stable: rebuild it only on purpose.
- **Local addresses:** control API 127.0.0.1:8160 (Dev build), 8162 (public app, when on), 8163 (test copies), Vite dev server 127.0.0.1:8161. Registry: `~/Repos/LocalCaddy/ports.toml`.
- **Checks before a commit:** `npm run build` (typecheck + build), `cd src-tauri && cargo clippy -q`.
- **Careful:** account emails and sign-ins live only in the app's folders on this Mac, never in the repo. Muse pages stop drawing while the window is covered: anything that must run then (reply detection) is driven by the app's 3-second heartbeat, never by the page's own timers. Never take full-screen screenshots (Ali's other windows); capture only the app's window.
