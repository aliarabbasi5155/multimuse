// Runs in every Muse page of the Android and iPhone apps (document start, muse.ai only). Same job as the desktop
// bridge: report signed-in state, new Muse replies and the account's live avatar to the app, through `MultiMuse`.
(function () {
  if (!/(^|\.)muse\.ai$/.test(location.hostname) || window.__mmBridge) return;
  window.__mmBridge = true;
  const post = (o) => { try { MultiMuse.postMessage(JSON.stringify(o)); } catch (e) {} };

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
  // Keep in step with the other bridge copy (src-tauri/src/bridge.js) and scripts/muse-check.mjs. On Muse's main page:
  // - "state": signed in (the message box), signed out (the sign-in form), or "unknown" when neither shows for
  //   30 seconds: then MultiMuse can't tell whether the account is signed in.
  // - "replies": "ok" when messages carry data-message-role / data-message-id (reply notifications read them),
  //   "broken" when Muse shows messages (their screen-reader labels) but none carries them, else "unknown".
  let unknownSince = 0;
  function compat(needsLogin) {
    if (location.pathname !== "/") { unknownSince = 0; return null; }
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
    const s = { kind: "status", needsLogin, compat: compat(needsLogin) };
    const key = JSON.stringify(s);
    if (key !== last) { last = key; post(s); }
  }

  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 80;
  /** True when the picture is (nearly) black. */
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
    try {
      const ctx = canvas.getContext("2d");
      ctx.drawImage(el, (w - side) / 2, (h - side) / 2, side, side, 0, 0, 80, 80);
      if (dark(ctx)) return; // a video's first frames can be black
      const img = canvas.toDataURL("image/jpeg", 0.8);
      if (img !== lastFrame) { lastFrame = img; post({ kind: "avatar", img }); }
      got = true;
    } catch (e) {}
  }
  // On the phone the face is a still picture: taken once a good frame is there, then refreshed once a minute
  // (a live copy of every account's video cost too much battery and made the app heavy).
  let got = false;
  setInterval(() => { if (!got) avatarFrame(); }, 1000);
  setInterval(avatarFrame, 60000);

  // Muse's looping avatar video keeps playing in accounts that aren't on screen: pause it there. Android hides those
  // pages (visibilitychange); on iPhone they lie outside the screen and the app calls __mmPark.
  function park(parked) {
    document.querySelectorAll("video").forEach((v) => {
      if (v.srcObject) return; // a call's video, never touched
      if (parked) { if (!v.paused) { v.dataset.mmPaused = "1"; v.pause(); } }
      else if (v.dataset.mmPaused) { delete v.dataset.mmPaused; v.play().catch(() => {}); }
    });
  }
  window.__mmPark = park;
  document.addEventListener("visibilitychange", () => park(document.hidden));

  // Android can't read files the page makes itself (blob: links): the app asks for them here. The file is taken at the
  // click, because pages often throw the link away right after it.
  let taken = null;
  addEventListener("click", (e) => {
    const a = e.target instanceof Element && e.target.closest("a[download]");
    if (a && a.href.startsWith("blob:")) taken = { url: a.href, name: a.download, file: fetch(a.href).then((r) => r.blob()) };
  }, true);
  window.__mmSave = async (url) => {
    const t = taken && taken.url === url ? taken : { name: "", file: fetch(url).then((r) => r.blob()) };
    try {
      const file = await t.file;
      if (file.size > 60e6) throw new Error("too big");
      const reader = new FileReader();
      reader.onload = () => post({ kind: "file", name: t.name, data: reader.result });
      reader.readAsDataURL(file);
    } catch (e) { post({ kind: "file" }); }
  };

  const seen = new Set();
  const pending = new Map();
  let quietUntil = Date.now() + 8000;
  let path = location.pathname;
  let lastText = "";
  function scanReplies() {
    if (location.pathname !== path) { path = location.pathname; quietUntil = Date.now() + 4000; }
    const fresh = [];
    document.querySelectorAll('[data-message-role="assistant"][data-message-id]').forEach((el) => {
      const id = el.getAttribute("data-message-id");
      if (!seen.has(id)) { seen.add(id); fresh.push(el); }
    });
    if (Date.now() >= quietUntil && fresh.length <= 3) fresh.forEach((el) => pending.set(el, Date.now()));
    pending.forEach((t, el) => {
      if (Date.now() - t < 3000) return;
      pending.delete(el);
      const text = messageText(el);
      if (text && text === lastText) return;
      lastText = text;
      post({ kind: "reply", text });
    });
  }

  addEventListener("pointerdown", () => post({ kind: "focus" }), true);
  setInterval(() => { status(); scanReplies(); }, 1500);
})();
