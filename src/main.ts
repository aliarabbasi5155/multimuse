// The sidebar: one button per Muse account, a home button, and the form to add an account.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Account = { id: string; name: string; login: string; note: string; color: string };
type Status = { url?: string; title?: string; unread?: number; needsLogin?: boolean };
type Snapshot = {
  accounts: Account[];
  current: string | null;
  status: Record<string, Status>;
  wide: boolean;
};

const PALETTE = ["#7c5cff", "#ff6b6b", "#2ec4b6", "#ffb703", "#3a86ff", "#ef476f", "#06d6a0", "#8338ec"];
const root = document.getElementById("app")!;
let state: Snapshot = { accounts: [], current: null, status: {}, wide: false };

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);

async function refresh() {
  state = await invoke<Snapshot>("accounts");
  render();
}

function accountButton(a: Account, i: number): string {
  const st = state.status[a.id] ?? {};
  const color = a.color || PALETTE[i % PALETTE.length];
  const tip = [a.name, a.login, a.note].filter(Boolean).join("\n");
  const badge = st.unread ? `<span class="badge">${st.unread}</span>` : "";
  const warn = st.needsLogin ? `<span class="warn" title="Not signed in">!</span>` : "";
  return `<button class="acct ${a.id === state.current ? "on" : ""}" data-id="${esc(a.id)}" title="${esc(tip)}">
      <span class="dot" style="background:${esc(color)}">${esc(a.name.slice(0, 1).toUpperCase())}${badge}${warn}</span>
      <span class="name">${esc(a.name)}</span>
    </button>`;
}

function render() {
  if (state.wide) {
    root.innerHTML = `<form class="add">
        <h2>Add a Muse account</h2>
        <label>Name<input name="name" required placeholder="aliar" /></label>
        <label>Sign-in email or phone<input name="login" placeholder="you@gmail.com" /></label>
        <label>Note<input name="note" placeholder="where else it runs" /></label>
        <label>Colour<input name="color" type="color" value="${PALETTE[state.accounts.length % PALETTE.length]}" /></label>
        <p class="hint">The email is typed into Muse's sign-in page for you; you only enter the code Muse sends.</p>
        <div class="row"><button type="button" class="ghost" id="cancel">Cancel</button><button type="submit">Add</button></div>
      </form>`;
    root.querySelector("#cancel")!.addEventListener("click", () => invoke("widen", { wide: false }).then(refresh));
    root.querySelector("form")!.addEventListener("submit", async (e) => {
      e.preventDefault();
      const f = new FormData(e.target as HTMLFormElement);
      await invoke("add", {
        name: String(f.get("name")).trim(),
        login: String(f.get("login")).trim(),
        note: String(f.get("note")).trim(),
        color: String(f.get("color")),
      });
      await refresh();
    });
    return;
  }
  root.innerHTML = `<nav>
      ${state.accounts.map(accountButton).join("")}
      ${state.accounts.length ? "" : `<p class="empty">No accounts yet</p>`}
    </nav>
    <footer>
      <button class="tool" id="home" title="Back to Muse's home page">⌂</button>
      <button class="tool" id="plus" title="Add a Muse account">+</button>
    </footer>`;
  root.querySelectorAll<HTMLButtonElement>(".acct").forEach((b) =>
    b.addEventListener("click", () => invoke("select", { id: b.dataset.id }).then(refresh)),
  );
  root.querySelector("#home")!.addEventListener("click", () => invoke("home", { id: state.current }));
  root.querySelector("#plus")!.addEventListener("click", () => invoke("widen", { wide: true }).then(refresh));
}

// Cmd/Ctrl + 1..9 picks an account while the sidebar has focus.
window.addEventListener("keydown", (e) => {
  const n = Number(e.key);
  if ((e.metaKey || e.ctrlKey) && n >= 1 && n <= state.accounts.length) {
    invoke("select", { id: state.accounts[n - 1].id }).then(refresh);
  }
});

listen<{ account: string; payload: Status }>("status", (e) => {
  const before = JSON.stringify(state.status[e.payload.account] ?? {});
  state.status[e.payload.account] = e.payload.payload;
  if (!state.wide && before !== JSON.stringify(e.payload.payload)) render();
});
listen("changed", refresh);
refresh();
