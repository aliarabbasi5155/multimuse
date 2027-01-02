// Our page, the shell: it fills the window under the accounts' Muse pages. It draws the account rail on the left,
// the bar above each pane, the dividers between panes (drag them to resize), and the full-window screens
// (welcome, add, edit, settings). Anything that must float over a Muse page is a native menu: our page lies under
// those pages, so its own pop-ups would be hidden.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Menu } from "@tauri-apps/api/menu";
import { Account, Geometry, ICONS, LOGO, PALETTE, PROJECT, Settings, State, colorOf, esc, face, getState, updateFace } from "./shared";

const root = document.getElementById("app")!;
let state: State;
/** The open screen: null (just the rail), "welcome", "add", "settings" or "edit:<id>". */
let screen: string | null = null;
let dragging: string | null = null;
/** A divider being dragged: the stage is then only moved, never re-drawn (that would end the drag). */
let resizing = false;
const isMac = () => state?.platform === "macos";
const MOD = () => (isMac() ? "⌘" : "Ctrl+");
const LAYOUT_ICON: Record<string, string> = { single: ICONS.single, columns: ICONS.columns, grid: ICONS.grid };

async function refresh() {
  state = await getState();
  document.body.classList.toggle("mac", state.platform === "macos");
  if (!state.accounts.length) screen = screen === "add" ? "add" : "welcome";
  else if (!state.overlay) screen = null;
  render();
}

async function openScreen(s: string | null) {
  screen = s;
  await invoke("overlay", { open: s !== null });
  render();
}

// ---------- the rail ----------

function railItem(a: Account, i: number): string {
  const unread = state.unread[a.id] ?? 0;
  const signedOut = state.status[a.id]?.needsLogin;
  const tip = [a.name, signedOut ? "Not signed in" : "", i < 9 ? `⌘${i + 1}` : ""].filter(Boolean).join("\n");
  const shown = state.panes.ids.includes(a.id) && state.panes.ids.length > 1;
  const tipMore = state.accounts.length > 1 && !shown ? `\n${MOD()}click: show beside the others` : "";
  return `<button class="acct ${a.id === state.current ? "on" : ""} ${shown ? "shown" : ""}" draggable="true" data-id="${esc(a.id)}" title="${esc(tip + tipMore)}">
      <span class="avatar" style="--c:${esc(colorOf(a, i))}">${face(a, i, state.avatars)}
        ${unread ? `<span class="badge">${unread > 99 ? "99+" : unread}</span>` : ""}
        ${signedOut ? `<span class="signed-out"></span>` : ""}
      </span>
      <span class="label">${esc(a.name)}</span>
    </button>`;
}

function renderRail(): string {
  return `<div class="rail">
      <div class="rail-top" data-tauri-drag-region></div>
      <nav class="accounts">${state.accounts.map(railItem).join("")}</nav>
      <div class="rail-tools">
        ${state.accounts.length > 1 ? `<button class="tool" id="layout" title="Layout: one account, side by side, grid">${LAYOUT_ICON[state.panes.mode] ?? ICONS.columns}</button>` : ""}
        <button class="tool" id="add" title="Add account (⌘N)">${ICONS.plus}</button>
        <button class="tool" id="settings" title="Settings (⌘,)">${ICONS.gear}</button>
      </div>
    </div>`;
}

const SEP = { item: "Separator" as const };

/** What you can do with one account on screen, or with one in the rail. */
function paneItems(id: string) {
  const onScreen = state.panes.ids.includes(id);
  const split = state.panes.ids.length > 1;
  const many = state.accounts.length > 1;
  const others = state.accounts.filter((a) => !state.panes.ids.includes(a.id));
  return [
    { text: "Muse home", action: () => invoke("nav", { action: "home", id }) },
    { text: "Reload", action: () => invoke("nav", { action: "reload", id }) },
    SEP,
    ...(many && !onScreen ? [{ text: "Show beside the others", action: () => invoke("pane", { id, action: "add" }) }] : []),
    ...(onScreen && others.length && !split
      ? [{ text: "Show beside", items: others.map((o) => ({ text: o.name, action: () => invoke("pane", { id: o.id, action: "add" }) })) }]
      : []),
    ...(onScreen && others.length && split
      ? [{ text: "Add to the screen", items: others.map((o) => ({ text: o.name, action: () => invoke("pane", { id: o.id, action: "add" }) })) }]
      : []),
    ...(split && onScreen
      ? [
          { text: "Show only this account", action: () => invoke("pane", { id, action: "only" }) },
          { text: "Remove from the screen", action: () => invoke("pane", { id, action: "remove" }) },
        ]
      : []),
    ...(many ? [SEP] : []),
    { text: "Edit account…", action: () => openScreen(`edit:${id}`) },
  ];
}

async function popup(items: ReturnType<typeof paneItems>) {
  const menu = await Menu.new({ items });
  await menu.popup();
}

async function layoutMenu() {
  await popup(
    state.layouts.map((l, i) => ({
      text: l.name,
      checked: l.id === state.panes.mode,
      accelerator: `CmdOrCtrl+Alt+${i + 1}`,
      action: () => invoke("layout_mode", { mode: l.id }),
    })),
  );
}

function wireRail() {
  root.querySelectorAll<HTMLButtonElement>(".acct").forEach((b) => {
    const id = b.dataset.id!;
    b.addEventListener("click", (e) => {
      if ((isMac() ? e.metaKey : e.ctrlKey) && state.accounts.length > 1) invoke("pane", { id, action: "add" });
      else invoke("select", { id });
    });
    b.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      popup(paneItems(id));
    });
    b.addEventListener("dragstart", (e) => {
      dragging = id;
      e.dataTransfer!.effectAllowed = "move";
      b.classList.add("dragging");
    });
    b.addEventListener("dragend", () => {
      dragging = null;
      b.classList.remove("dragging");
      const ids = [...root.querySelectorAll<HTMLElement>(".acct")].map((x) => x.dataset.id!);
      if (ids.join() !== state.accounts.map((a) => a.id).join()) invoke("reorder", { ids });
    });
    // While dragging, the buttons are moved in place (re-drawing them would end the drag).
    b.addEventListener("dragover", (e) => {
      if (!dragging || dragging === id) return;
      e.preventDefault();
      const nav = b.parentElement!;
      const src = nav.querySelector<HTMLElement>(`[data-id="${CSS.escape(dragging)}"]`);
      if (!src) return;
      const kids = [...nav.children];
      nav.insertBefore(src, kids.indexOf(src) < kids.indexOf(b) ? b.nextSibling : b);
    });
  });
  root.querySelector("#layout")?.addEventListener("click", layoutMenu);
  root.querySelector("#add")?.addEventListener("click", () => openScreen("add"));
  root.querySelector("#settings")?.addEventListener("click", () => openScreen("settings"));
}

// ---------- the screens ----------

function shell(title: string, body: string, closable = true): string {
  return `<div class="screen">
      <div class="screen-drag" data-tauri-drag-region></div>
      <div class="card">
        <header><h1>${title}</h1>${closable ? `<button class="icon-btn" id="close" title="Close (Esc)">${ICONS.close}</button>` : ""}</header>
        ${body}
      </div>
    </div>`;
}

function welcome(): string {
  return `<div class="screen">
      <div class="screen-drag" data-tauri-drag-region></div>
      <div class="welcome">
        ${LOGO}
        <h1>All your Muse accounts, one window</h1>
        <p class="lead">Add each account once. MultiMuse keeps every one signed in on its own and running side by side.</p>
        <ul class="points">
          <li>${ICONS.layers}<div><b>Separate and signed in</b><span>Each account has its own cookies and storage. Sign in once, stay signed in.</span></div></li>
          <li>${ICONS.bell}<div><b>Never miss a reply</b><span>A notification and a badge when a Muse answers in an account you aren't looking at.</span></div></li>
          <li>${ICONS.lock}<div><b>Stays on your computer</b><span>No servers, no tracking. Your accounts talk only to Muse.</span></div></li>
        </ul>
        <button class="primary big" id="first">Add your first account</button>
        <p class="fine">Also on Android: <a href="#" data-link="${PROJECT}/releases/latest">get the app</a> · iPhone coming soon.</p>
        <p class="fine">MultiMuse is an independent open-source app. It is not made by or affiliated with Meta.</p>
      </div>
    </div>`;
}

function swatches(selected: string): string {
  const colors = PALETTE.includes(selected) ? PALETTE : [selected, ...PALETTE];
  return `<div class="swatches">${colors.map(
    (c) => `<button type="button" class="swatch ${c === selected ? "on" : ""}" data-color="${c}" style="--c:${c}" title="${c}"></button>`,
  ).join("")}</div>`;
}

function accountForm(a?: Account): string {
  const color = a?.color || PALETTE[state.accounts.length % PALETTE.length];
  const editing = !!a;
  return shell(
    editing ? "Edit account" : "Add a Muse account",
    `<form id="account-form">
      <label>Name<input name="name" required maxlength="40" placeholder="Work, Personal, Research…" value="${esc(a?.name ?? "")}" autofocus /></label>
      <small class="hint">After you add it, sign in to Muse in its page. Its picture here then follows the account's own Muse avatar.</small>
      <label>Colour${swatches(color)}<input type="hidden" name="color" value="${esc(color)}" /></label>
      <p class="error" id="form-error"></p>
      <div class="actions">
        <button type="button" class="ghost" id="cancel">Cancel</button>
        <button type="submit" class="primary">${editing ? "Save" : "Add account"}</button>
      </div>
    </form>
    ${
      editing
        ? `<section class="danger">
        <h2>Remove this account</h2>
        <label class="check"><input type="checkbox" id="forget" checked /> Also delete its sign-in and data from this computer</label>
        <button class="danger-btn" id="remove">Remove ${esc(a!.name)}</button>
      </section>`
        : ""
    }`,
    state.accounts.length > 0,
  );
}

function toggle(id: keyof Settings, on: boolean, title: string, text: string): string {
  return `<label class="row-toggle"><div><b>${title}</b><span>${text}</span></div>
      <input type="checkbox" class="switch" data-setting="${id}" ${on ? "checked" : ""} /></label>`;
}

function settingsScreen(): string {
  const s = state.settings;
  const mod = state.platform === "macos" ? "⌘" : "Ctrl+";
  const keys = [
    [`${mod}1 … ${mod}9`, "Show account 1 to 9"],
    ["Ctrl+Tab / Ctrl+Shift+Tab", "Next / previous account"],
    [`${mod}N`, "Add an account"],
    [`${mod}E`, "Edit the account on screen"],
    [`${mod}R`, "Reload"],
    [`${mod}[ / ${mod}]`, "Back / forward"],
    [`${mod}Shift+H`, "Muse home"],
    [`${mod}${state.platform === "macos" ? "⌥" : "Alt+"}1 … 3`, "Layout: one account, side by side, grid"],
    [`${mod}click an account`, "Show it beside the others"],
    ["Drag a divider", "Resize the panes (double-click: equal sizes)"],
  ];
  const where = state.platform === "macos"
    ? "System Settings → Notifications → MultiMuse"
    : state.platform === "windows" ? "Settings → System → Notifications" : "your desktop's notification settings";
  return shell(
    "Settings",
    `<section>
      <h2>Notifications</h2>
      ${toggle("notifications", s.notifications, "Notify me about replies", "When a Muse answers in an account you aren't looking at.")}
      ${toggle("notification_preview", s.notification_preview, "Show the reply's first words", "Off: the notification only says “New reply”.")}
      <div class="row-action">
        <div><b>Try it</b><span>Nothing shows up? Allow MultiMuse in ${esc(where)}.</span></div>
        <button class="ghost" id="test-notification">Send a test notification</button>
      </div>
      <p class="hint-line" id="test-result"></p>
    </section>
    <section>
      <h2>Muse compatibility</h2>
      <p class="hint-line">MultiMuse watches every account for changes to Muse's site that would break it, and tells you with a notification.</p>
      <ul class="compat">${compatRows()}</ul>
    </section>
    <section>
      <h2>On your phone</h2>
      <div class="row-action">
        <div><b>${ICONS.phone} Android</b><span>The same accounts side by side, with reply notifications. Android 8 or later.</span></div>
        <button class="ghost" data-link="${PROJECT}/releases/latest">Get the Android app</button>
      </div>
      <div class="row-action">
        <div><b>${ICONS.phone} iPhone and iPad</b><span>Coming soon.</span></div>
      </div>
    </section>
    <section>
      <h2>Keyboard</h2>
      <dl class="keys">${keys.map(([k, v]) => `<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join("")}</dl>
    </section>
    <section>
      <h2>Developers</h2>
      ${toggle("control_api", s.control_api, "Local control API", `Lets scripts on this computer read and drive your accounts (127.0.0.1:${s.control_port}, token in the app's data folder). Takes effect after a restart.`)}
    </section>
    <section class="about">
      ${LOGO}<div><b>MultiMuse ${esc(state.version)}${state.dev ? " · Dev" : ""}</b>
      <span>Independent open-source app, not affiliated with Meta. Your data stays on this computer.</span></div>
    </section>`,
  );
}

/** One line per account: does Muse's page still have what MultiMuse relies on? */
function compatRows(): string {
  return state.accounts
    .map((a) => {
      const c = state.status[a.id]?.compat;
      let cls = "wait";
      let text = "Not checked yet: open its Muse page once.";
      if (c?.replies === "broken") [cls, text] = ["bad", "Muse changed its site: new replies can't be spotted. An update of MultiMuse fixes this."];
      else if (c?.state === "unknown") [cls, text] = ["bad", "Muse changed its site: MultiMuse can't tell whether it is signed in."];
      else if (c?.state === "signed-out") [cls, text] = ["wait", "Sign in to check it."];
      else if (c?.state === "signed-in" && c.replies === "ok") [cls, text] = ["ok", "Works"];
      else if (c?.state === "signed-in") [cls, text] = ["ok", "Signed in; replies are checked once a chat has messages."];
      const icon = cls === "ok" ? ICONS.check : cls === "bad" ? ICONS.alert : "";
      return `<li class="${cls}"><b>${esc(a.name)}</b><span>${icon}${esc(text)}</span></li>`;
    })
    .join("") + (state.accounts.some((a) => state.status[a.id]?.compat?.replies === "broken" || state.status[a.id]?.compat?.state === "unknown")
      ? `<li class="report"><button class="ghost" data-link="${PROJECT}/issues">Report it</button></li>`
      : "");
}

function wireScreen() {
  root.querySelectorAll<HTMLElement>("[data-link]").forEach((b) => b.addEventListener("click", () => invoke("open_link", { url: b.dataset.link })));
  root.querySelector("#close")?.addEventListener("click", () => openScreen(null));
  root.querySelector("#cancel")?.addEventListener("click", () => openScreen(null));
  root.querySelector("#first")?.addEventListener("click", () => openScreen("add"));

  const form = root.querySelector<HTMLFormElement>("#account-form");
  if (form) {
    form.querySelectorAll<HTMLButtonElement>(".swatch").forEach((b) =>
      b.addEventListener("click", () => {
        form.querySelectorAll(".swatch").forEach((x) => x.classList.remove("on"));
        b.classList.add("on");
        (form.elements.namedItem("color") as HTMLInputElement).value = b.dataset.color!;
      }),
    );
    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      const f = new FormData(form);
      const fields = { name: String(f.get("name")), color: String(f.get("color")) };
      try {
        if (screen?.startsWith("edit:")) {
          const id = screen.slice(5);
          await invoke("update", { id, ...fields });
          await invoke("select", { id });
        } else {
          await invoke("add", fields);
        }
        screen = null;
        await refresh();
      } catch (err) {
        root.querySelector("#form-error")!.textContent = String(err);
      }
    });
  }
  root.querySelector("#remove")?.addEventListener("click", async () => {
    const id = screen!.slice(5);
    const forget = root.querySelector<HTMLInputElement>("#forget")!.checked;
    await invoke("remove", { id, forget });
    screen = null;
    await refresh();
  });
  root.querySelector("#test-notification")?.addEventListener("click", async () => {
    const out = root.querySelector("#test-result")!;
    try {
      const when = await invoke<string>("test_notification");
      out.textContent =
        when === "later"
          ? "Now click another app (for example Finder): the test notification shows the moment MultiMuse isn't in front. That's when macOS shows MultiMuse's notifications."
          : "Sent. It should appear in a second or two.";
    } catch (err) {
      out.textContent = `It could not be sent: ${err}`;
    }
  });
  root.querySelectorAll<HTMLInputElement>("[data-setting]").forEach((input) =>
    input.addEventListener("change", async () => {
      const value = { ...state.settings, [input.dataset.setting!]: input.checked };
      await invoke("save_settings", { value });
      state.settings = value;
    }),
  );
}

// ---------- the panes: a bar above each, dividers between them ----------

function bar(p: Geometry["panes"][number]): string {
  const i = state.accounts.findIndex((a) => a.id === p.id);
  const a = state.accounts[i];
  if (!a) return "";
  const st = state.status[a.id] ?? {};
  const split = state.geometry.panes.length > 1;
  const focused = split && state.current === a.id;
  const m = MOD();
  const btn = (nav: string, icon: string, title: string, off = false) =>
    `<button class="nb" data-nav="${nav}" title="${title}" ${off ? "disabled" : ""}>${icon}</button>`;
  return `<div class="pbar ${split ? "split" : ""} ${focused ? "focused" : ""}" data-pane="${esc(a.id)}" data-tauri-drag-region>
      <span class="mini" style="--c:${esc(colorOf(a, i))}">${face(a, i, state.avatars)}</span>
      <b data-tauri-drag-region>${esc(a.name)}</b>
      ${st.needsLogin ? `<span class="chip">Not signed in</span>` : ""}
      <span class="spacer" data-tauri-drag-region></span>
      <div class="controls">
        <div class="group">
          ${btn("back", ICONS.back, `Back (${m}[)`, st.back === false)}
          ${btn("forward", ICONS.forward, `Forward (${m}])`, st.forward === false)}
        </div>
        ${btn("reload", ICONS.reload, `Reload (${m}R)`)}
        <button class="nb" data-more title="More">${ICONS.more}</button>
      </div>
    </div>`;
}

const structure = (g: Geometry) => JSON.stringify([g.panes.map((p) => p.id), g.dividers.map((d) => d.axis + d.index)]);
let drawn = "";

/** Draws the bars and dividers for the current state and geometry. */
function renderStage() {
  const stage = root.querySelector<HTMLElement>("#stage");
  if (!stage || !state) return;
  const g = state.geometry;
  stage.innerHTML =
    g.panes.map(bar).join("") +
    g.dividers.map((d, k) => `<div class="divider ${d.axis}" data-k="${k}" title="Drag to resize · double-click: equal sizes"><i></i></div>`).join("");
  drawn = structure(g);
  place();
  wireStage(stage);
}

/** Moves the bars and dividers to where the geometry says (cheap: no re-drawing). */
function place() {
  const g = state.geometry;
  const at = (el: HTMLElement, r: { x: number; y: number; w: number; h: number }) => {
    el.style.transform = `translate(${r.x}px, ${r.y}px)`;
    el.style.width = `${r.w}px`;
    el.style.height = `${r.h}px`;
  };
  root.querySelectorAll<HTMLElement>(".pbar").forEach((el) => {
    const p = g.panes.find((x) => x.id === el.dataset.pane);
    if (p) at(el, { ...p, h: g.bar });
  });
  root.querySelectorAll<HTMLElement>(".divider").forEach((el) => {
    const d = g.dividers[Number(el.dataset.k)];
    if (d) at(el, d);
  });
}

function wireStage(stage: HTMLElement) {
  stage.querySelectorAll<HTMLElement>(".pbar").forEach((el) => {
    const id = el.dataset.pane!;
    el.addEventListener("mousedown", () => {
      if (state.geometry.panes.length > 1 && state.current !== id) invoke("select", { id });
    });
    el.querySelectorAll<HTMLButtonElement>("[data-nav]").forEach((b) =>
      b.addEventListener("click", (e) => {
        e.stopPropagation();
        if (b.dataset.nav === "reload") {
          b.classList.remove("spin");
          void b.offsetWidth;
          b.classList.add("spin");
        }
        invoke("nav", { action: b.dataset.nav, id });
      }),
    );
    el.querySelector("[data-more]")!.addEventListener("click", (e) => {
      e.stopPropagation();
      popup(paneItems(id));
    });
    el.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      popup(paneItems(id));
    });
  });
  stage.querySelectorAll<HTMLElement>(".divider").forEach((el) => {
    el.addEventListener("pointerdown", (e) => startResize(el, e));
    el.addEventListener("dblclick", () => {
      const d = state.geometry.dividers[Number(el.dataset.k)];
      if (d) invoke("resize_panes", { axis: d.axis, sizes: [], done: true });
    });
  });
}

/** Dragging a divider: the two tracks beside it share their space anew; each keeps at least a usable size. */
function startResize(el: HTMLElement, e: PointerEvent) {
  const g = state.geometry;
  const d = g.dividers[Number(el.dataset.k)];
  if (!d || e.button !== 0) return;
  e.preventDefault();
  try {
    el.setPointerCapture(e.pointerId);
  } catch {
    /* no capture: the drag still works while the pointer stays on the divider */
  }
  el.classList.add("active");
  resizing = true;
  const cols = d.axis === "cols";
  const sizes = [...(cols ? g.cols : g.rows)];
  const i = d.index;
  const start = cols ? g.area.x : g.area.y;
  const room = (cols ? g.area.w : g.area.h) - g.gap * (sizes.length - 1);
  const before = sizes.slice(0, i).reduce((a, b) => a + b, 0);
  const pair = sizes[i] + sizes[i + 1];
  const min = Math.min((cols ? 260 : 180) / room, pair / 2);
  let pending: number[] | null = null;
  let busy = false;
  // One resize at a time on its way to the app (the newest sizes win); the last one, sent after the others
  // have arrived, is saved.
  const push = (done = false) => {
    if (done) {
      if (busy) return void setTimeout(() => push(true), 16);
      pending = null;
      invoke("resize_panes", { axis: d.axis, sizes, done: true });
      return;
    }
    if (busy || !pending) return;
    busy = true;
    const s = pending;
    pending = null;
    invoke("resize_panes", { axis: d.axis, sizes: s, done: false }).finally(() => {
      busy = false;
      push();
    });
  };
  const move = (ev: PointerEvent) => {
    const at = cols ? ev.clientX : ev.clientY;
    const f = Math.max(min, Math.min(pair - min, (at - start - i * g.gap - g.gap / 2) / room - before));
    sizes[i] = f;
    sizes[i + 1] = pair - f;
    pending = [...sizes];
    push();
  };
  const up = () => {
    el.removeEventListener("pointermove", move);
    el.removeEventListener("pointerup", up);
    el.removeEventListener("pointercancel", up);
    el.classList.remove("active");
    resizing = false;
    push(true);
  };
  el.addEventListener("pointermove", move);
  el.addEventListener("pointerup", up);
  el.addEventListener("pointercancel", up);
}

/** Draws the rail, and the open screen only when `withScreen` (so typing in a form is never wiped). */
function render(withScreen = true) {
  if (!state) return;
  if (withScreen || !root.querySelector("#rail-slot")) {
    let body = "";
    if (screen === "welcome") body = welcome();
    else if (screen === "add") body = accountForm();
    else if (screen === "settings") body = settingsScreen();
    else if (screen?.startsWith("edit:")) {
      const a = state.accounts.find((x) => x.id === screen!.slice(5));
      body = a ? accountForm(a) : "";
    }
    root.innerHTML = `<div class="with-screen"><div id="rail-slot"></div>${body}</div><div id="stage"></div>`;
    if (body) wireScreen();
  }
  const slot = root.querySelector<HTMLElement>("#rail-slot")!;
  slot.innerHTML = state.accounts.length || !screen ? renderRail() : "";
  wireRail();
  if (!resizing) renderStage();
}

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && screen && screen !== "welcome") openScreen(null);
});

listen("changed", async () => {
  const before = screen;
  state = await getState();
  if (!state.accounts.length) screen = screen === "add" ? "add" : "welcome";
  else if (!state.overlay) screen = null;
  // A closed screen must go: it lies under the Muse pages and would show in the gaps between them.
  render(screen !== before);
});
listen<Geometry>("geometry", (e) => {
  if (!state) return;
  state.geometry = e.payload;
  if (resizing || structure(e.payload) === drawn) place();
  else renderStage();
});
listen<{ account: string; img: string }>("avatar", (e) => {
  if (state) state.avatars[e.payload.account] = e.payload.img;
  updateFace(e.payload.account, e.payload.img);
});
listen<string>("screen", (e) => {
  screen = e.payload;
  getState().then((s) => {
    state = s;
    render();
  });
});
refresh();
