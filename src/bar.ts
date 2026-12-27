// The bar above the account on screen: who it is, and back / reload / home. Also the window's drag area.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ICONS, colorOf, esc, getState } from "./shared";

const root = document.getElementById("app")!;

async function render() {
  const state = await getState();
  const i = state.accounts.findIndex((a) => a.id === state.current);
  const a = state.accounts[i];
  if (!a) {
    root.innerHTML = "";
    return;
  }
  const signedOut = state.status[a.id]?.needsLogin;
  root.innerHTML = `<div class="bar" data-tauri-drag-region>
      <span class="dot" style="--c:${esc(colorOf(a, i))}"></span>
      <b data-tauri-drag-region>${esc(a.name)}</b>
      ${a.login ? `<span class="muted" data-tauri-drag-region>${esc(a.login)}</span>` : ""}
      ${signedOut ? `<span class="chip">Not signed in</span>` : ""}
      <span class="spacer" data-tauri-drag-region></span>
      <button class="icon-btn" data-nav="back" title="Back (⌘[)">${ICONS.back}</button>
      <button class="icon-btn" data-nav="forward" title="Forward (⌘])">${ICONS.forward}</button>
      <button class="icon-btn" data-nav="reload" title="Reload (⌘R)">${ICONS.reload}</button>
      <button class="icon-btn" data-nav="home" title="Muse home (⌘⇧H)">${ICONS.home}</button>
    </div>`;
  root.querySelectorAll<HTMLButtonElement>("[data-nav]").forEach((b) =>
    b.addEventListener("click", () => invoke("nav", { action: b.dataset.nav })),
  );
}

listen("changed", render);
render();
