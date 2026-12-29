// Runs inside every Muse page of one account (injected before the page's own scripts).
// It reports the page's state and new Muse replies to MultiMuse, keeps Muse's sign-in
// page clean, sends links to other sites to the system browser, and returns the results of control-API code.
(function () {
  if (!/(^|\.)muse\.ai$/.test(location.hostname)) return;
  const ACCOUNT = __ACCOUNT__;
  const send = (kind, payload) => {
    const ipc = window.__TAURI_INTERNALS__;
    if (ipc) ipc.invoke("report", { account: ACCOUNT, kind, payload }).catch(() => {});
  };
  const plain = (v) => {
    try { return v === undefined ? null : JSON.parse(JSON.stringify(v)); } catch (e) { return String(v); }
  };
  window.__mm = {
    done: (id, ok, value) => send("eval", { id, ok, value: plain(value) }),
    tick: () => { status(); scanReplies(); },
  };

  // ---- page state: signed in or not ----
  // <shared: sign-in> The same in both bridge copies (scripts/muse-check.mjs compares them).
  // Signed out, Muse shows its sign-in form inside a long advertising page. Only Muse's logo, the form and the legal
  // links stay, centred, and nothing scrolls unless the form itself is taller than the pane. Every rule needs the form
  // (AUTH) inside Muse's landing page, so if Muse changes that page it simply shows as Muse made it. All later steps
  // (code, name, two-factor) happen inside AUTH; Muse's dialogs lie outside <main>
  // and stay, except its "Meet Muse for Windows" advertisement.
  const AUTH = '[data-testid="native-auth-access-pane"]';
  const LANDING = `[aria-labelledby="landing-hero-title"] ${AUTH}`;
  const PAGE = `main:has(${LANDING})`;
  const AREA = `${PAGE} [role="region"]:has(${LANDING})`;
  const CLEAN = `
    ${PAGE} *:not(:has(${AUTH})):not(:has(> ${AUTH}) *):not(img[src*="muse-logo"]):not(footer):not(footer :has(nav)):not(footer nav, footer nav *) { display: none !important; }
    body:has(${LANDING}) > [data-radix-popper-content-wrapper]:has(a[href*="get.microsoft.com"], [data-pel-click*="upsell"]) { display: none !important; }
    ${AREA} { display: flex !important; flex-direction: column !important; align-items: center !important; box-sizing: border-box !important;
      padding: 20px !important; overflow: hidden auto !important; scrollbar-width: none !important; }
    ${AREA} *:has(${AUTH}):not(:has(> ${AUTH})), ${AREA} footer, ${AREA} footer *:has(nav) { display: contents !important; }
    ${AREA} img[src*="muse-logo"] { width: 72px !important; height: 72px !important; margin: auto 0 20px !important; flex: none !important; }
    ${AREA} :has(> ${AUTH}) { width: min(408px, 100%) !important; margin: 0 !important; padding: 0 !important; flex: none !important; }
    ${AREA} footer nav { display: flex !important; flex-wrap: wrap !important; justify-content: center !important; gap: 4px 20px !important;
      margin: auto 0 0 !important; padding-top: 28px !important; font-size: 12px !important; opacity: .6 !important; flex: none !important; }
    /* Short panes (two accounts on a phone, a grid): tighter, so it still fits without scrolling. */
    @media (max-height: 460px) {
      ${AREA} { padding: 10px 20px !important; }
      ${AREA} img[src*="muse-logo"] { width: 40px !important; height: 40px !important; margin-bottom: 4px !important; }
      ${AREA} footer nav { padding-top: 10px !important; }
    }`;
  try {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(CLEAN);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  } catch (e) { /* an old web view: the page stays as Muse made it */ }

  // Signed out: the form is there (any language), or the page says so in English.
  const signedOutPage = () =>
    !!document.querySelector(AUTH) || /Log in or create an account/i.test(document.body ? document.body.innerText.slice(0, 4000) : "");

  // A message's text: its screen-reader label is "Assistant message: ..." in the page's language.
  function messageText(el) {
    const label = el.querySelector(".sr-only");
    const text = ((label && label.textContent) || "").trim();
    return (text ? text.replace(/^[^:：]{1,60}[:：]\s*/, "") : el.innerText || "").trim();
  }
  // </shared: sign-in>

  let last = "";
  let signedIn = false;
  // ---- compatibility: does Muse's page still have what MultiMuse relies on? ----
  // Keep in step with the other bridge copy (mobile/android/app/src/main/assets/bridge.js) and scripts/muse-check.mjs. On Muse's main page:
  // - "state": signed in (the message box), signed out (the sign-in form), or "unknown" when neither shows for
  //   30 seconds: then MultiMuse can't tell whether the account is signed in.
  // - "replies": "ok" when messages carry data-message-role / data-message-id (reply notifications read them),
  //   "broken" when Muse shows messages (their screen-reader labels) but none carries them, else "unknown".
  let unknownSince = 0;
  function compat(needsLogin) {
    // Not on Muse's first page, or on a "no internet" page in its place (no scripts at all).
    if (location.pathname !== "/" || !document.scripts.length) { unknownSince = 0; return null; }
    let state = signedIn ? "signed-in" : needsLogin ? "signed-out" : "";
    if (!state) {
      unknownSince = unknownSince || Date.now();
      state = Date.now() - unknownSince > 30000 ? "unknown" : "loading";
    } else unknownSince = 0;
    let replies = "unknown";
    if (signedIn) {
      const marked = document.querySelectorAll('[data-message-role="assistant"][data-message-id]').length;
      const labelled = !marked && [...document.querySelectorAll(".sr-only")].some((e) => /^(User|Assistant) message:/i.test(e.textContent || ""));
      replies = marked ? "ok" : labelled ? "broken" : "unknown";
    }
    return { state, replies };
  }

  function status() {
    // Signed in = the chat's message box is there. Only without one is the page searched for the sign-in form.
    signedIn = !!document.querySelector('textarea, [contenteditable="true"]');
    const needsLogin = !signedIn && signedOutPage();
    const s = { url: location.href, title: document.title, needsLogin, compat: compat(needsLogin) };
    // Whether back / forward lead anywhere (browsers with the Navigation API).
    const nav = window.navigation;
    if (nav && "canGoBack" in nav) { s.back = nav.canGoBack; s.forward = nav.canGoForward; }
    const key = JSON.stringify(s);
    if (key !== last) { last = key; send("status", s); }
  }
  if (window.navigation) window.navigation.addEventListener("currententrychange", () => setTimeout(status, 50));

  // ---- the account's own avatar (a looping video or a picture), mirrored live into MultiMuse ----
  // Frames are copied through a small canvas a few times a second while the page is drawn; a covered window
  // stops the page's timers, and then there is nothing to see anyway.
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 80;
  /** True when the picture is (nearly) black: a video's first frames can be. */
  function dark(ctx) {
    const d = ctx.getImageData(0, 0, 80, 80).data;
    let sum = 0, n = 0;
    for (let i = 0; i < d.length; i += 64) { sum += d[i] * 0.3 + d[i + 1] * 0.59 + d[i + 2] * 0.11; n++; }
    return sum / n < 18;
  }
  let lastFrame = "";
  function avatarFrame() {
    if (!signedIn) return; // the sign-in page has a video of the Muse character too
    const el = document.querySelector("video") || document.querySelector('img[src*="/avatars/"]');
    if (!el || (el.tagName === "VIDEO" && el.readyState < 2)) return;
    const w = el.videoWidth || el.naturalWidth, h = el.videoHeight || el.naturalHeight;
    if (!w || !h) return;
    const side = Math.min(w, h);
    const ctx = canvas.getContext("2d");
    try {
      ctx.drawImage(el, (w - side) / 2, (h - side) / 2, side, side, 0, 0, 80, 80);
      if (dark(ctx)) return;
      const img = canvas.toDataURL("image/jpeg", 0.8);
      if (img !== lastFrame) { lastFrame = img; send("avatar", { img }); }
    } catch (e) { /* a picture from another site cannot be copied */ }
  }
  setInterval(avatarFrame, 200);

  // ---- clicking into this page gives its pane the focus ----
  addEventListener("pointerdown", () => send("focus", {}), true);

  // ---- new replies: Muse marks each message with data-message-role and a unique data-message-id ----
  // The page's own timers are slowed to a crawl while the window is covered, so the app drives this:
  // it calls __mm.tick() every few seconds, which runs even then.
  const seen = new Set();
  const pending = new Map(); // message element -> when it appeared
  const started = Date.now();
  let quietUntil = started + 8000; // messages already there when the page opens are history
  let path = location.pathname;
  let dirty = true;
  let lastText = "";
  new MutationObserver(() => { dirty = true; }).observe(document, { childList: true, subtree: true });

  function scanReplies() {
    if (location.pathname !== path) { path = location.pathname; quietUntil = Date.now() + 4000; }
    if (dirty) {
      dirty = false;
      const fresh = [];
      document.querySelectorAll('[data-message-role="assistant"][data-message-id]').forEach((el) => {
        const id = el.getAttribute("data-message-id");
        if (!seen.has(id)) { seen.add(id); fresh.push(el); }
      });
      // Opening another chat brings many old messages at once: that is history, not a reply.
      if (Date.now() >= quietUntil && fresh.length <= 3) fresh.forEach((el) => pending.set(el, Date.now()));
    }
    // A reply is read a few seconds after it appears, so a streamed answer is (mostly) complete.
    pending.forEach((t, el) => {
      if (Date.now() - t < 3000) return;
      pending.delete(el);
      const text = messageText(el);
      if (text && text === lastText) return;
      lastText = text;
      send("reply", { text });
    });
  }

  // ---- links that leave Meta's own sites open in the system browser ----
  const META = /(^|\.)(muse\.ai|meta\.com|facebook\.com|fbcdn\.net|instagram\.com|whatsapp\.com)$/;
  document.addEventListener("click", (e) => {
    const a = e.target instanceof Element ? e.target.closest("a[href]") : null;
    if (!a) return;
    const url = new URL(a.href, location.href);
    if (/^https?:$/.test(url.protocol) && !META.test(url.hostname)) {
      e.preventDefault();
      send("open", { url: url.href });
    }
  }, true);

  addEventListener("load", status);
})();
