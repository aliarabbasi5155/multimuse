<p align="center"><img src="design/icon.png" width="96" alt="" /></p>

<h1 align="center">MultiMuse</h1>

<p align="center">All your Muse accounts in one window: each signed in on its own, all running side by side.</p>

<p align="center"><img src="docs/screenshot.png" width="820" alt="MultiMuse with several accounts in the rail and one Muse page open" /></p>

[Muse](https://muse.ai) signs in one account per browser or app. MultiMuse is a small desktop app that keeps
several accounts open at once. Every account is Muse's own web app in its own browser profile, so their
sign-ins never mix, and the ones you are not looking at keep running and tell you when they reply.

> MultiMuse is an independent open-source project. It is not made by, endorsed by or affiliated with Meta.

## Features

- **One window, many accounts.** A rail of accounts on the left, each with its own colour. Switch with a click,
  `⌘1`–`⌘9` or `Ctrl+Tab`. Drag to reorder.
- **Separate and signed in.** Each account has its own cookies and storage. Sign in once; it stays signed in.
- **Never miss a reply.** A notification and an unread badge (also on the Dock icon) when a Muse answers in an
  account you are not looking at. The preview text can be turned off.
- **Side by side.** Show one account, any number side by side, or a grid (`⌘⌥1`–`⌘⌥3`, or the layout
  button in the rail). Drag the dividers to resize the panes; `⌘`-click an account to add it to the screen.
- **Live faces.** Once an account is signed in, its rail icon is that Muse's own animated avatar, kept in sync.
- **Calls work.** Muse's voice calls get the microphone (macOS asks once).
- **Private.** No servers, no analytics, no accounts of ours. Your accounts talk only to Muse. Removing an account
  can also delete its sign-in from your computer.
- **Light.** Built with [Tauri](https://tauri.app): it uses the system's web view, about 13 MB.

## Install

Download the latest build for your system from [Releases](../../releases).

- **macOS 14 or later** (Apple Silicon or Intel). The app is not notarized by Apple yet: the first time,
  right-click MultiMuse in Applications and choose **Open**, then **Open** again.
- **Windows 10/11** (needs the WebView2 runtime, already part of Windows 11).
- **Linux** (AppImage or .deb; WebKitGTK 4.1).

- **Android 8 or later**: an early build (`mobile/android`), with the accounts in a bottom bar and two at once
  stacked.
- **iPhone and iPad (iOS 17 or later)**: works on the simulator (`mobile/ios`); not in the App Store yet.

## Use

1. Click **Add your first account** and give it a name.
2. Sign in to Muse in the page that opens. Repeat for each account.
3. Right-click an account for Edit, Reload or Muse home; settings are behind the gear (`⌘,`).

| Shortcut (macOS; Ctrl on Windows/Linux) | Does |
| --- | --- |
| `⌘1` … `⌘9` | Show account 1 to 9 |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous account |
| `⌘⌥1` … `⌘⌥3` | One account / side by side / grid |
| `⌘N` / `⌘E` | Add an account / edit the one on screen |
| `⌘R`, `⌘[`, `⌘]`, `⌘⇧H` | Reload, back, forward, Muse home |

## Privacy and data

Everything stays on your computer:

| What | Where (macOS) |
| --- | --- |
| Account list and settings | `~/Library/Application Support/com.multimuse.desktop/` |
| Each account's sign-in, cookies, storage | `~/Library/WebKit/com.multimuse.desktop/WebsiteDataStore/<profile id>` |

On Windows and Linux the same live in the app's data folder. MultiMuse sends nothing anywhere: the only network
traffic is each account's own Muse page.

## For developers

```sh
npm install
npx tauri dev                     # run from source (Vite on 127.0.0.1:8161)
npx tauri build                   # installers for this system
cd mobile/android && ./gradlew assembleDebug   # the Android app (Android Studio's JDK and SDK)
cd mobile/ios && xcodegen generate && open MultiMuse.xcodeproj   # the iPhone app (Xcode, brew install xcodegen)
```

- `src/` our page, the shell (`index.html`, `main.ts`): it lies under the Muse pages and draws the account rail,
  the bar above each pane, the dividers and the full-window screens.
- `src-tauri/src/` the app: window and menu (`lib.rs`), accounts and their web views (`accounts.rs`),
  settings, the control API (`control.rs`), and `bridge.js`, the small script that runs in each Muse page.
- `mobile/android/` the Android app: native Kotlin, one WebView profile per account, the same bridge script.
- `mobile/ios/` the iPhone and iPad app: native Swift, one WebKit profile per account, the Android app's bridge script.
- Muse's pages can call exactly one app command (`report`); see `src-tauri/capabilities/`.
- Pushing a tag `v*` builds macOS, Windows and Linux on GitHub Actions into a draft release.

**Local control API** (off by default; Settings → Developers): `127.0.0.1:8162`, every request with
`Authorization: Bearer <token>` from `control-token` in the app's data folder. `GET /state`,
`POST /select/<id>`, `POST /home/<id>`, `POST /layout/<single|columns|grid>`, `POST /eval/<id>` (the body of an async function, run in that
account's page; its return value comes back as JSON). `scripts/mm` wraps it (`MM_FLAVOR=desktop`).

**Known limits.** When the whole window is covered or minimised, the system pauses its web pages; replies that
arrive then show when you come back. The Windows and Linux apps are checked automatically with signed-out accounts
(`scripts/smoke.mjs`); fewer people have used them signed in than the Mac app.

### When Muse changes its site

MultiMuse relies on a few things in Muse's pages (the message box, the sign-in text, and the
`data-message-role` / `data-message-id` marks on messages). The app checks them in every signed-in account and
tells you when one is gone (Settings → Muse compatibility). Maintainers run the same check daily:

```sh
node scripts/muse-check.mjs           # public checks, plus signed-in ones through a running app's control API
```

`.github/workflows/muse-check.yml` runs the public part every day; `scripts/launchd/` schedules the full check on
a Mac (a notification on a problem).

## Licence

[MIT](LICENSE)
