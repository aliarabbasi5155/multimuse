// Runs inside every Muse page of one account (injected before the page's own scripts).
// It reports the page's state and new Muse replies to MultiMuse, types the account's sign-in email into Muse's
// login form, sends links to other sites to the system browser, and returns the results of control-API code.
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
  let last = "";
  let signedIn = false;
  function status() {
    // Signed in = the chat's message box is there. Only without one is the page's text read (that is slow on a
    // long chat): the sign-in page says "Log in or create an account".
    signedIn = !!document.querySelector('textarea, [contenteditable="true"]');
    const text = signedIn || !document.body ? "" : document.body.innerText.slice(0, 4000);
    const s = { url: location.href, title: document.title, needsLogin: !signedIn && /Log in or create an account/i.test(text) };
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
      const label = el.querySelector(".sr-only");
      const text = ((label && label.textContent) || el.innerText || "").replace(/^\s*Assistant message:\s*/i, "").trim();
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
