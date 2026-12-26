// Runs inside every Muse page of one account (injected before the page's own scripts).
// It reports the page's state to MultiMuse, types the account's sign-in email into Muse's login form,
// sends links to other sites to the system browser, and returns the results of code the control API runs.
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
  window.__mm = { done: (id, ok, value) => send("eval", { id, ok, value: plain(value) }) };

  let last = "";
  function status() {
    const text = document.body ? document.body.innerText.slice(0, 4000) : "";
    const m = document.title.match(/\((\d+)\)/);
    const s = {
      url: location.href,
      title: document.title,
      unread: m ? Number(m[1]) : 0,
      needsLogin: /Log in or create an account/i.test(text),
    };
    const key = JSON.stringify(s);
    if (key !== last) { last = key; send("status", s); }
  }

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

  // Links that leave Meta's own sites open in the system browser instead of replacing the Muse page.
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

  setInterval(() => { status(); prefill(); }, 2000);
  addEventListener("load", status);
})();
