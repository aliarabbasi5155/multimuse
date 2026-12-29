---
source: ../iphone.md
source-hash: 7814ca433322
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [iphone.md](../iphone.md)

# اپ iPhone

## خلاصه

یک اپ native برای iPhone و iPad (iOS 17 یا جدیدتر) که مثل نسخه Android کار می‌کند: یک bar روی هر pane، دو account هم‌زمان، badgeها و reply notificationها، و همیشه dark. هر account پروفایل WebKit مخصوص خود را دارد، بنابراین sign-inها با هم mix نمی‌شوند. روی simulator اجرا می‌شود؛ نصب روی iPhone واقعی به یک Apple developer account نیاز دارد (Q-PRD-2).

## User story

> به‌عنوان کسی که از چند account Muse استفاده می‌کند، می‌خواهم آن‌ها روی iPhone من هم باشند و هر کدام sign-in بماند. — `user:ali` 2026-12-29

## نحوه کارکرد

- `Model.swift` accountها و accountهایی را که روی screen هستند نگه می‌دارد؛ `MainViewController.swift` paneها، menuها و badgeها را مدیریت می‌کند؛ `AccountPage.swift` صفحه Muse یک account را مدیریت می‌کند (linkها، downloadها، callها و errorها)؛ `PaneBar.swift` bar را مدیریت می‌کند.
- Script موجود در صفحه‌های Muse همان فایل اپ Android است (`mobile/android/app/src/main/assets/bridge.js`) و در world جداگانه‌ای اجرا می‌شود که صفحه Muse نمی‌تواند آن را ببیند.
- صفحه‌هایی که روی screen نیستند خارج از آن منتقل می‌شوند، نه اینکه hide شوند: iOS صفحه‌های hidden را pause می‌کند و replyهای آن‌ها باید detect شوند.

## تصمیم‌ها

- **IOS-1 · Native Swift، نه Tauri mobile.** دلیل: profileهای جداگانه برای هر account به profile API خود WebKit نیاز دارند، مثل Android (AND-1). — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-2 · iOS 17 یا جدیدتر.** دلیل: نسخه‌های قدیمی‌تر نمی‌توانند برای هر account یک profile جداگانه و lasting نگه دارند. — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-3 · دو تا هم‌زمان: یکی بالا و یکی پایین، یا کنار هم روی iPad یا phone در حالت افقی؛ هنگام تایپ روی phone عمودی، فقط pane‌ای که تایپ می‌کنید باقی می‌ماند.** — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-4 · روی simulator و روی GitHub تست شده است.** دلیل: Ali iPhone ندارد (`user:ali` 2026-12-29)؛ UI testها به تنظیم Mac نیاز دارند که رمز عبور او را می‌پرسد. هزینه: Mac minuteها در repo خصوصی ده برابر حساب می‌شوند، بنابراین فقط وقتی phone app تغییر کند اجرا می‌شود. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29

## Watch out

- iOS بلافاصله بعد از ترک app آن را pause می‌کند: replyهایی که در این مدت می‌رسند، هنگام بازگشت نمایش داده می‌شوند. notification در هر زمان نیاز به یک server از خودمان دارد، که با «هیچ چیز از device شما خارج نمی‌شود» در PRD-3 در تضاد است.
- پروژه Xcode با `xcodegen generate` در `mobile/ios` generate می‌شود و هرگز edit یا commit نمی‌شود.

## تاریخچه

- 2026-12-29 · نسخه اول ([iPhone app](https://github.com/aliarabbasi5155/multimuse/issues/7)).

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
93e2064697
7f12c8c687
5e99f3f60a
56cff30eed
ea2949d118
bbcd9dde6e
88f2a4720b
119bd8b7db
9186ef0458
32490a85df
6454dcfedc
c5b9dba7f8
d2bac876ed
a670716d39
d602a47b3e
c3898ea78f
baac5f1d3a
82084b6149
0fb3aad2b3
-->
