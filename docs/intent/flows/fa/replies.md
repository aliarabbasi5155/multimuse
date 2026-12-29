---
source: ../replies.md
source-hash: 35c57ac9d7e8
translated-with: deepseek:deepseek-chat
translated: 2026-12-27
---

> ترجمه‌ی ماشینی، برای خواندن راحت‌تر. مرجع، نسخه‌ی انگلیسی است: [replies.md](../replies.md)

# یک Muse در اکانتی جواب می‌دهد که به آن نگاه نمی‌کنید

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

## مراحل

1. شما در اکانت A کار می‌کنید؛ Muse اکانت B یک task را تمام می‌کند و جواب می‌دهد.
2. صفحه‌ی B جواب را گزارش می‌کند؛ اپ آن را unread حساب می‌کند، مگر اینکه موقع استفاده از پنجره، B روی صفحه باشد.
3. rail و Dock تعداد را نشان می‌دهند؛ یک notification چند کلمه‌ی اول را نشان می‌دهد (Settings می‌تواند آن‌ها را پنهان کند).

## امتحان کنید

از یک Muse چیزی بپرسید، فوراً به یک app دیگر سوییچ کنید و منتظر جوابش بمانید: یک notification و یک badge در Dock. Edge case: وقتی پنجره مدت زیادی پوشیده است، جواب‌ها موقع برگشتن شما نشان داده می‌شوند.

<!-- translation blocks: hashes of the English blocks above, so unchanged ones stay unchanged
1bde835325
4544b08336
3ac53b872f
920141307f
d8bd2f8429
2b8ab8a3a6
783ce224fe
19775ab6c7
-->
