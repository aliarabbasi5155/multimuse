# MultiMuse

Several Muse accounts in one window. Each account is Muse's own web app (https://muse.ai) in a web view with
its own browsing profile, so every account stays signed in on its own and keeps running while another is on
screen. Built with Tauri 2 (Rust core, the sidebar in TypeScript).

## Use

- Click an account in the sidebar (or Cmd+1…9) to show it. `⌂` takes the shown account back to Muse's home page.
- `+` adds an account. Its sign-in email is typed into Muse's login page for you; you only enter the code.
- Sign-ins are kept: you sign in to each account once.

Your data stays on this computer: the account list in
`~/Library/Application Support/com.multimuse.desktop/accounts.json`, each sign-in in
`~/Library/WebKit/com.multimuse.desktop/WebsiteDataStore/<profile id>`.

## Build

```sh
npm install
npx tauri dev                    # dev run (sidebar from Vite on 127.0.0.1:8161)
npx tauri build --bundles app    # src-tauri/target/release/bundle/macos/MultiMuse.app
```

Needs macOS 14+ (per-account profiles). Windows, Linux, Android and iOS come next.

## Control API (for tools, not people)

`127.0.0.1:8160`, every request with `Authorization: Bearer <token>` from the app folder's `control-token`.
`scripts/mm state | select <id> | home <id> | eval <id>` wraps it. `eval` runs the body of an async
function in an account's page and returns its result.
