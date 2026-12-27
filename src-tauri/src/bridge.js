// Runs inside every Muse page of one account (injected before the page's own scripts).
// It reports the page's state and new Muse replies to MultiMuse, types the account's sign-in email into Muse's
// login form, sends links to other sites to the system browser, and returns the results of control-API code.
(function () {
  if (!/(^|\.)muse\.ai$/.test(location.hostname)) return;
  const ACCOUNT = __ACCOUNT__;
  const LOGIN = __LOGIN__;
  const send = (kind, payload) => {
    const ipc = window.__TAURI_INTERNALS__;
    if (ipc) ipc.invoke("report", { account: ACCOUNT, kind, payload }).catch(() => {});
  };
  const plain = (v) => {
    try { return v === undefined ? null : JSON.parse(JSON.stringify(v)); } catch (e) { return String(v); }
  };
  window.__mm = {
    done: (id, ok, value) => send("eval", { id, ok, value: plain(value) }),
    tick: () => { status(); prefill(); scanReplies(); },
  };

  // ---- page state: signed in or not ----
  let last = "";
  function status() {
    const text = document.body ? document.body.innerText.slice(0, 4000) : "";
    const s = { url: location.href, title: document.title, needsLogin: /Log in or create an account/i.test(text) };
    const key = JSON.stringify(s);
    if (key !== last) { last = key; send("status", s); }
  }

  // ---- the sign-in email, typed once into Muse's login form ----
  function prefill() {
    if (!LOGIN) return;
    const box = [...document.querySelectorAll("input")].find((i) =>
      /email|mobile|phone/i.test([i.type, i.name, i.placeholder, i.getAttribute("aria-label"), i.autocomplete].join(" ")),
    );
    if (!box || box.value || box.dataset.mmFilled || document.activeElement === box) return;
    box.dataset.mmFilled = "1";
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(box, LOGIN);
    box.dispatchEvent(new Event("input", { bubbles: true }));
  }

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
