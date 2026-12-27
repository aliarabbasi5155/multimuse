// Runs in every Muse page of the Android app (document start, muse.ai only). Same job as the desktop bridge:
// report signed-in state, new Muse replies and the account's live avatar to the app, through `MultiMuse`.
(function () {
  if (!/(^|\.)muse\.ai$/.test(location.hostname) || window.__mmBridge) return;
  window.__mmBridge = true;
  const post = (o) => { try { MultiMuse.postMessage(JSON.stringify(o)); } catch (e) {} };

  let last = "";
  let signedIn = false;
  // ---- compatibility: does Muse's page still have what MultiMuse relies on? ----
  // Keep in step with the other bridge copy (src-tauri/src/bridge.js) and scripts/muse-check.mjs. On Muse's main page:
  // - "state": signed in (the message box), signed out (the sign-in text), or "unknown" when neither shows for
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
    // Signed in = the chat's message box is there. Only without one is the page's text read (that is slow on a
    // long chat): the sign-in page says "Log in or create an account".
    signedIn = !!document.querySelector('textarea, [contenteditable="true"]');
    const text = signedIn || !document.body ? "" : document.body.innerText.slice(0, 4000);
    const needsLogin = !signedIn && /Log in or create an account/i.test(text);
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

  // Muse's looping avatar video keeps playing in accounts that aren't on screen: pause it there.
  document.addEventListener("visibilitychange", () => {
    document.querySelectorAll("video").forEach((v) => {
      if (v.srcObject) return; // a call's video, never touched
      if (document.hidden) { if (!v.paused) { v.dataset.mmPaused = "1"; v.pause(); } }
      else if (v.dataset.mmPaused) { delete v.dataset.mmPaused; v.play().catch(() => {}); }
    });
  });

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
      const label = el.querySelector(".sr-only");
      const text = ((label && label.textContent) || el.innerText || "").replace(/^\s*Assistant message:\s*/i, "").trim();
      if (text && text === lastText) return;
      lastText = text;
      post({ kind: "reply", text });
    });
  }

  addEventListener("pointerdown", () => post({ kind: "focus" }), true);
  setInterval(() => { status(); scanReplies(); }, 1500);
})();
