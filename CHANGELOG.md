# Changelog

## 0.2.1 (unreleased)

- New app icon on every platform: a Muse with headphones behind three glass windows (source:
  `design/icon-art.png`; `design/icon.swift` builds every size from it).
- Fixed: on a fresh install, "Add your first account" did nothing; the add-account form now opens.

## 0.2.0 (2026-12-30)

First public release: macOS, Windows, Linux and Android; the iPhone app builds from source.

- Muse's sign-in page is clean: its logo, the form and the legal links, without the long advertising page and
  without scrolling, on the computer and the phone.
- Fixed: on a computer or phone set to another language than English, signed-out accounts weren't recognised and
  MultiMuse wrongly said "Muse changed its site".
- First iPhone and iPad app (`mobile/ios`, iOS 17 or later): the same bar and menus as on Android, two accounts at
  once, badges and reply notifications. It runs on the simulator; it is not in the App Store yet.
- Windows and Linux: opened and checked for real (screenshots on GitHub at every change). Fixed: light Muse pages in
  the dark app, a window bigger than small laptop screens, Muse's "get the Windows app" pop-up over the sign-in
  form, and on Linux the bars hidden under the menu.
- Fixed: pieces of the welcome screen could show between two panes.
- Files your Muse offers are saved to Downloads, on the computer and the phone (nothing happened before).
- Opened without internet, MultiMuse says so and Muse appears by itself once you are connected.
- Android 0.2.4: Back goes back in Muse's page instead of leaving the app (Android 16 and later); two accounts sit side
  by side when the phone is on its side, and while you type the pane you type in takes all the room; a page that
  Android ends to save memory opens again instead of closing the app; opening an account clears its notification.
- Layouts: one account, side by side, or a grid, with as many accounts on screen as you like; drag the dividers
  to resize the panes (double-click: equal sizes); ⌘-click an account to show it beside the others; ⌘⌥1–3.
- Each signed-in account's icon is its Muse's live, animated avatar.
- Voice calls: the app now asks macOS for the microphone (calls failed silently before).
- Accounts need only a name; the sign-in email field is gone.
- First Android build (`mobile/android`). Android 0.2.2: each pane has a bar at the top like the desktop's: tap the
  account's name to switch accounts or add one (long-press one for rename, colour, remove), the split button shows
  two at once (the panes glide into place), back, forward, reload and a ⋯ menu with soft-opening cards; account
  pictures are still images refreshed once a minute and Muse's avatar video pauses in accounts not on screen, so
  the app is lighter; the initial letter fits its circle and long names are cut with "…".
- New look (designed in Google Stitch): account rail, full-window screens, and a quiet bar on each pane
  (back / forward, reload, and a ⋯ menu with Muse home and the pane's actions).
- Welcome screen; add, edit, reorder (drag) and remove accounts; removing can also delete the account's sign-in.
- Accounts not on screen keep running: a notification and a Dock badge when a Muse replies there.
- Menu with shortcuts: ⌘1–9 accounts, Ctrl+Tab next, ⌘N add, ⌘E edit, ⌘R reload, ⌘[ ⌘] back/forward.
- Settings: notifications (with a test button), reply preview, local control API (off by default).
- Muse compatibility: every signed-in account is checked for changes to Muse's site that would break
  MultiMuse (sign-in detection, reply notifications); a notification and Settings say so. Maintainers also
  run `scripts/muse-check.mjs` daily.
- Settings and the welcome screen point to the Android app (iPhone coming).
- Light on the computer: the live avatars and the reply check cost a fraction of what they did in early builds.
- Remembers the window's size and place; one copy of the app at a time; closing the window on macOS keeps it running.

## 0.1.0

- Several Muse accounts in one window, each in its own profile; sign-in email typed in for you.
