// The bar above one pane: which account it shows (its live avatar and name), and back / reload / home.
// There is one bar per pane; window.__PANE says which. The bars are also the window's drag area.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ICONS, colorOf, esc, face, getState, updateFace } from "./shared";

const PANE: number = (window as unknown as { __PANE?: number }).__PANE ?? 0;
const root = document.getElementById("app")!;

async function render() {
  const state = await getState();
  const id = state.panes.ids[PANE];
  const i = state.accounts.findIndex((a) => a.id === id);
  const a = state.accounts[i];
  if (!a) {
    root.innerHTML = "";
    return;
  }
  const signedOut = state.status[a.id]?.needsLogin;
  const split = state.panes.ids.length > 1;
  const focused = split && state.panes.focus === PANE;
  root.innerHTML = `<div class="bar ${focused ? "focused" : ""} ${split ? "split" : ""}" data-tauri-drag-region>
      <span class="mini" style="--c:${esc(colorOf(a, i))}">${face(a, i, state.avatars)}</span>
      <b data-tauri-drag-region>${esc(a.name)}</b>
      ${signedOut ? `<span class="chip">Not signed in</span>` : ""}
      <span class="spacer" data-tauri-drag-region></span>
      <button class="icon-btn" data-nav="back" title="Back">${ICONS.back}</button>
      <button class="icon-btn" data-nav="forward" title="Forward">${ICONS.forward}</button>
      <button class="icon-btn" data-nav="reload" title="Reload">${ICONS.reload}</button>
      <button class="icon-btn" data-nav="home" title="Muse home">${ICONS.home}</button>
    </div>`;
  root.querySelectorAll<HTMLButtonElement>("[data-nav]").forEach((b) =>
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("nav", { action: b.dataset.nav, id: a.id });
    }),
  );
  root.querySelector(".bar")!.addEventListener("mousedown", () => {
    if (split && !focused) invoke("focus_pane", { index: PANE });
  });
}

listen("changed", render);
listen<{ account: string; img: string }>("avatar", (e) => updateFace(e.payload.account, e.payload.img));
render();
