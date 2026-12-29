---
source: ../iphone.md
source-hash: 6f87d6357ffb
translated-with: copilot:auto
translated: 2026-12-29
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [iphone.md](../iphone.md)

# iPhone app

## خلاصه

یک اپ native برای iPhone و iPad (iOS 17 یا نسخه‌های جدیدتر) که مثل نسخه Android کار می‌کند: یک bar روی هر pane، دو account هم‌زمان، badgeها و reply notificationها، و همیشه dark. هر account پروفایل WebKit مخصوص خود را دارد تا sign-inها با هم قاطی نشوند. روی simulator اجرا می‌شود؛ برای نصب روی iPhone واقعی به Apple developer account نیاز است (Q-PRD-2).

## User story

> از آنجا که از چند account Muse استفاده می‌کنم، دوست دارم آن‌ها روی iPhone من هم باشند و هر کدام وارد شده باقی بماند. — `user:ali` 2026-12-29

## نحوه کارکرد

- `Model.swift` accountها و اینکه کدام‌ها روی صفحه هستند را مدیریت می‌کند؛ `MainViewController.swift` paneها، menuها و badgeها را مدیریت می‌کند؛ `AccountPage.swift` صفحه Muse هر account را (linkها، downloadها، callها و errorها) مدیریت می‌کند؛ `PaneBar.swift` bar را مدیریت می‌کند.
- script داخل صفحه‌های Muse همان فایل اپ Android است (`mobile/android/app/src/main/assets/bridge.js`) و در world جداگانه‌ای اجرا می‌شود که صفحه Muse نمی‌تواند آن را ببیند.
- صفحه‌هایی که روی صفحه نیستند از آن خارج می‌شوند، نه اینکه hidden شوند: iOS صفحه‌های hidden را توقف می‌کند و باید replyهای آن‌ها بررسی شوند.

## تصمیم‌ها

- **IOS-1 · Native Swift، نه Tauri mobile.** دلیل: profileهای جداگانه برای هر account به profile API خودِ WebKit نیاز دارند، مثل Android (AND-1). — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-2 · iOS 17 یا نسخه‌های جدیدتر.** دلیل: نسخه‌های قدیمی نمی‌توانند برای هر account یک profile جداگانه و دائمی نگه دارند. — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-3 · دو account هم‌زمان: یکی بالا و یکی پایین، کنار هم روی iPad یا گوشی در حالت افقی؛ در گوشی عمودی، هنگام تایپ فقط pane ای که تایپ می‌کنید باقی می‌ماند.** — `ai:claude-code/opus-5.6` 2026-12-29
- **IOS-4 · تست روی simulator روی GitHub.** دلیل: Ali آیفون ندارد (`user:ali` 2026-12-29)؛ UI testها به تنظیم macOS نیاز دارند که رمز عبور او را می‌پرسد. هزینه: Mac minuteها در private repo ده برابر حساب می‌شوند، پس فقط هنگام تغییر phone app اجرا می‌شود. ✳️ — `ai:claude-code/opus-5.6` 2026-12-29

## نکات قابل توجه

- iOS بلافاصله بعد از ترک app آن را pause می‌کند: replyهایی که در آن زمان می‌رسند، هنگام بازگشت نمایش داده می‌شوند. notification در هر زمان نیازمند یک server متعلق به ما است، خلاف «nothing leaves your device» در PRD-3.
- پروژه Xcode با اجرای `xcodegen generate` در `mobile/ios` generate می‌شود و هرگز edit یا commit نمی‌شود.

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
