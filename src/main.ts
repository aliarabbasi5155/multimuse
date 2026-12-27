// The account rail on the left. When a screen is open (welcome, add, edit, settings) this page covers the window.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Menu } from "@tauri-apps/api/menu";
import { Account, ICONS, LOGO, PALETTE, Settings, State, colorOf, esc, face, getState, updateFace } from "./shared";

const root = document.getElementById("app")!;
let state: State;
/** The open screen: null (just the rail), "welcome", "add", "settings" or "edit:<id>". */
let screen: string | null = null;
let dragging: string | null = null;

async function refresh() {
  state = await getState();
  document.body.classList.toggle("mac", state.platform === "macos");
  if (!state.accounts.length) screen = "welcome";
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
  return `<button class="acct ${a.id === state.current ? "on" : ""} ${shown ? "shown" : ""}" draggable="true" data-id="${esc(a.id)}" title="${esc(tip)}">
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
        ${state.accounts.length > 1 ? `<button class="tool" id="layout" title="Layout: one account, side by side, stacked…">${ICONS.layout}</button>` : ""}
        <button class="tool" id="add" title="Add account (⌘N)">${ICONS.plus}</button>
        <button class="tool" id="settings" title="Settings (⌘,)">${ICONS.gear}</button>
      </div>
    </div>`;
}

async function accountMenu(id: string) {
  const menu = await Menu.new({
    items: [
      { id: "edit", text: "Edit…", action: () => openScreen(`edit:${id}`) },
      { id: "reload", text: "Reload", action: () => invoke("select", { id }).then(() => invoke("nav", { action: "reload" })) },
      { id: "home", text: "Muse home", action: () => invoke("select", { id }).then(() => invoke("nav", { action: "home" })) },
    ],
  });
  await menu.popup();
}

async function layoutMenu() {
  const menu = await Menu.new({
    items: state.layouts.map((l, i) => ({
      id: l.id,
      text: `${l.id === state.panes.mode ? "✓ " : "   "}${l.name}`,
      accelerator: `CmdOrCtrl+Alt+${i + 1}`,
      action: () => invoke("layout_mode", { mode: l.id }),
    })),
  });
  await menu.popup();
}

function wireRail() {
  root.querySelectorAll<HTMLButtonElement>(".acct").forEach((b) => {
    const id = b.dataset.id!;
    b.addEventListener("click", () => invoke("select", { id }));
    b.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      accountMenu(id);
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
    [`${mod}${state.platform === "macos" ? "⌥" : "Alt+"}1 … 5`, "Layout: one, side by side, stacked, three, grid"],
  ];
  return shell(
    "Settings",
    `<section>
      <h2>Notifications</h2>
      ${toggle("notifications", s.notifications, "Notify me about replies", "When a Muse answers in an account you aren't looking at.")}
      ${toggle("notification_preview", s.notification_preview, "Show the reply's first words", "Off: the notification only says “New reply”.")}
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

function wireScreen() {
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
  root.querySelectorAll<HTMLInputElement>("[data-setting]").forEach((input) =>
    input.addEventListener("change", async () => {
      const value = { ...state.settings, [input.dataset.setting!]: input.checked };
      await invoke("save_settings", { value });
      state.settings = value;
    }),
  );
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
    root.innerHTML = `<div class="with-screen"><div id="rail-slot"></div>${body}</div>`;
    if (body) wireScreen();
  }
  const slot = root.querySelector<HTMLElement>("#rail-slot")!;
  slot.innerHTML = state.accounts.length || !screen ? renderRail() : "";
  wireRail();
}

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && screen && screen !== "welcome") openScreen(null);
});

listen("changed", async () => {
  state = await getState();
  if (!state.accounts.length) screen = "welcome";
  else if (!state.overlay) screen = null;
  render(false);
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
