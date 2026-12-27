// Runs in every Muse page of the Android app (document start, muse.ai only). Same job as the desktop bridge:
// report signed-in state, new Muse replies and the account's live avatar to the app, through `MultiMuse`.
(function () {
  if (!/(^|\.)muse\.ai$/.test(location.hostname) || window.__mmBridge) return;
  window.__mmBridge = true;
  const post = (o) => { try { MultiMuse.postMessage(JSON.stringify(o)); } catch (e) {} };

  let last = "";
  let signedIn = false;
  function status() {
    // Signed in = the chat's message box is there. Only without one is the page's text read (that is slow on a
    // long chat): the sign-in page says "Log in or create an account".
    signedIn = !!document.querySelector('textarea, [contenteditable="true"]');
    const text = signedIn || !document.body ? "" : document.body.innerText.slice(0, 4000);
    const s = { kind: "status", needsLogin: !signedIn && /Log in or create an account/i.test(text) };
    const key = JSON.stringify(s);
    if (key !== last) { last = key; post(s); }
  }

  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 80;
  let lastFrame = "";
  function avatarFrame() {
    if (!signedIn) return; // the sign-in page has a video of the Muse character too
    const el = document.querySelector("video") || document.querySelector('img[src*="/avatars/"]');
    if (!el || (el.tagName === "VIDEO" && el.readyState < 2)) return;
    const w = el.videoWidth || el.naturalWidth, h = el.videoHeight || el.naturalHeight;
    if (!w || !h) return;
    const side = Math.min(w, h);
    try {
      canvas.getContext("2d").drawImage(el, (w - side) / 2, (h - side) / 2, side, side, 0, 0, 80, 80);
      const img = canvas.toDataURL("image/jpeg", 0.8);
      if (img !== lastFrame) { lastFrame = img; post({ kind: "avatar", img }); }
    } catch (e) {}
  }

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
  setInterval(avatarFrame, 200);
  setInterval(() => { status(); scanReplies(); }, 1500);
})();
