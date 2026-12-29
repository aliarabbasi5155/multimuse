#!/usr/bin/env node
// Opens the real desktop app and checks its main journeys through the local control API, with screenshots. For CI
// (Windows, Linux, macOS) and by hand. It needs the network (Muse's sign-in page) but no Muse account.
//
//   npx tauri build --debug --no-bundle --config src-tauri/tauri.smoke.conf.json
//   node scripts/smoke.mjs [folder for the screenshots]
//
// The smoke build is an app of its own (com.multimuse.smoke): it never touches the real app's accounts.
import { execFileSync, spawn } from "node:child_process";
import { lookup } from "node:dns/promises";
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, platform } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const ID = "com.multimuse.smoke";
const PORT = 8164;
const OS = platform();
const shots = process.argv[2] ?? "smoke";
const data = OS === "darwin" ? join(homedir(), "Library/Application Support", ID) : OS === "win32" ? join(process.env.APPDATA, ID) : join(process.env.XDG_CONFIG_HOME ?? join(homedir(), ".config"), ID);
const exe = new URL(
  OS === "darwin" ? "../src-tauri/target/debug/bundle/macos/MultiMuse Smoke.app/Contents/MacOS/multimuse" : `../src-tauri/target/debug/multimuse${OS === "win32" ? ".exe" : ""}`,
  import.meta.url,
);
const accounts = ["one", "two"].map((id, i) => ({ id, name: ["Work", "Personal"][i], color: "", profile: `00000000-0000-4000-8000-00000000000${i + 1}` }));

let app;
let failed = 0;
const check = (name, ok, more = "") => {
  if (!ok) failed++;
  const line = `${ok ? "ok  " : "FAIL"}  ${name}${more && !ok ? `: ${typeof more === "string" ? more : JSON.stringify(more)}` : ""}`;
  console.log(line);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `- ${line}\n`); // on the run's page
};

function start() {
  app = spawn(decodeURIComponent(exe.pathname).replace(/^\/([A-Z]:)/, "$1"), { stdio: "inherit" });
  app.on("exit", (code) => (app.code = code ?? "signal"));
}

async function call(method, path, body) {
  const token = readFileSync(join(data, "control-token"), "utf8").trim();
  const r = await fetch(`http://127.0.0.1:${PORT}${path}`, { method, body, headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(35000) });
  return r.json();
}
const run = async (id, js) => { const r = await call("POST", `/eval/${id}`, js); return r.ok ? r.value : r; };

/** Waits until `test` gives something true (its last answer is returned either way). */
async function until(test, seconds) {
  let last;
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await sleep(500)) {
    if (app.code !== undefined) return last;
    last = await test().catch((e) => String(e));
    if (last && typeof last !== "string") return last;
  }
  return last;
}

function shot(name) {
  mkdirSync(shots, { recursive: true });
  const file = join(shots, `${OS}-${name}.png`);
  try {
    if (OS === "linux") execFileSync("import", ["-window", "root", file]);
    if (OS === "win32")
      execFileSync("powershell", ["-NoProfile", "-Command", `Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b=[Windows.Forms.SystemInformation]::VirtualScreen; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); $i.Save('${file}')`]);
  } catch (e) {
    console.log(`      no screenshot ${name}: ${e.message.split("\n")[0]}`);
  }
}

const signedOut = (s) => accounts.every((a) => s.status?.[a.id]?.needsLogin === true);

rmSync(data, { recursive: true, force: true });
mkdirSync(data, { recursive: true });
writeFileSync(join(data, "settings.json"), JSON.stringify({ notifications: true, control_api: true, control_port: PORT }));
writeFileSync(join(data, "accounts.json"), JSON.stringify(accounts));
try {
  start();
  let s = await until(() => call("GET", "/state"), 40);
  check("the app opens", s?.accounts?.length === 2, app.code !== undefined ? `it ended (${app.code})` : s);
  s = await until(async () => { const x = await call("GET", "/state"); return signedOut(x) && x; }, 60);
  check("both accounts load Muse and are seen as signed out", s && typeof s !== "string", (await call("GET", "/state")).status);
  await sleep(4000);
  shot("1-one");

  const g = (await call("GET", "/state")).geometry;
  const size = await run("one", "return [innerWidth, innerHeight]");
  check("the page fills its pane", Math.abs(size[0] - g.panes[0].w) < 3 && Math.abs(size[1] - (g.panes[0].h - g.bar)) < 3, { size, pane: g.panes[0] });
  const win = await run("one", "return { y: screenY, sw: screen.availWidth, sh: screen.availTop + screen.availHeight }");
  check("the window fits the screen", g.area.x + g.area.w <= win.sw + 1 && win.y - g.bar + g.area.h <= win.sh + 1, { area: g.area, win });
  check("the page is dark, like the app", await run("one", `return matchMedia("(prefers-color-scheme: dark)").matches`));
  const clean = await run("one", `const p = document.querySelector('[data-testid="native-auth-access-pane"]');
    return { form: !!p && p.getBoundingClientRect().height > 100, extras: [...document.querySelectorAll('[data-pel-click="landing_get_apps_click"], a[href*="get.microsoft.com"]')].some((e) => e.getClientRects().length),
      scrolls: [...document.querySelectorAll("*")].some((e) => /auto|scroll/.test(getComputedStyle(e).overflowY) && e.clientHeight && e.scrollHeight > e.clientHeight + 1) }`);
  check("the sign-in page is clean and doesn't scroll", clean.form && !clean.extras && !clean.scrolls, clean);

  await run("one", `localStorage.setItem("mm-smoke", "one"); document.cookie = "mmsmoke=one; max-age=86400; path=/; secure"`);
  const other = await run("two", `return [localStorage.getItem("mm-smoke"), document.cookie.includes("mmsmoke")]`);
  check("accounts don't share storage or cookies", other[0] === null && other[1] === false, other);

  await call("POST", "/layout/columns");
  await sleep(2500);
  s = await call("GET", "/state");
  const w = [await run("one", "return innerWidth"), await run("two", "return innerWidth")];
  check("side by side: both pages take half the window", s.geometry.panes.length === 2 && s.geometry.panes.every((p, i) => Math.abs(p.w - w[i]) < 3), { panes: s.geometry.panes, w });
  shot("2-side-by-side");
  await call("POST", "/screen/settings");
  await sleep(1500);
  shot("3-settings");
  await call("POST", "/screen/add");
  await sleep(1000);
  shot("4-add");
  const n = await call("POST", "/notify-test");
  check("a notification can be sent", n.ok === true, n);
  await sleep(1500);
  shot("5-notification");

  // A file made by the page, as Muse's own downloads are. Only on GitHub: it lands in the Downloads folder.
  if (process.env.CI) {
    const file = join(homedir(), "Downloads", "multimuse-smoke.txt");
    rmSync(file, { force: true });
    await run("one", `const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob(["smoke"])); a.download = "multimuse-smoke.txt"; document.body.append(a); a.click(); a.remove();`);
    const saved = await until(async () => existsSync(file) && readFileSync(file, "utf8"), 15);
    check("a file a page offers lands in Downloads", saved === "smoke", saved);
  }

  await call("POST", "/layout/single");
  await call("POST", "/select/two");
  await sleep(1000);

  app.kill();
  await until(async () => app.code !== undefined, 10);
  start();
  await until(async () => { const x = await call("GET", "/state"); return signedOut(x) && x; }, 60);
  s = await call("GET", "/state");
  check("after a restart the same account is on screen", s.current === "two", s.current);
  const kept = await run("one", `return [localStorage.getItem("mm-smoke"), document.cookie.includes("mmsmoke")]`);
  check("after a restart each account keeps its storage and cookies", kept[0] === "one" && kept[1] === true, kept);

  // Opened without internet: Muse must come by itself once it is back. Only on GitHub: it makes muse.ai unreachable.
  if (process.env.CI && OS !== "darwin") {
    // Windows: a dead address for muse.ai. Linux remembers addresses for minutes, so its firewall refuses muse.ai instead.
    const hosts = "C:\\Windows\\System32\\drivers\\etc\\hosts";
    const before = OS === "win32" ? readFileSync(hosts, "utf8") : "";
    const ips = OS === "linux" ? (await lookup("muse.ai", { all: true })).map((a) => a.address) : [];
    const cut = (on) => {
      if (OS === "win32") return writeFileSync(hosts, on ? `${before}\n127.0.0.1 muse.ai\n` : before);
      for (const ip of ips) execFileSync("sudo", [ip.includes(":") ? "ip6tables" : "iptables", on ? "-I" : "-D", "OUTPUT", "-d", ip, "-j", "REJECT"]);
    };
    app.kill();
    await until(async () => app.code !== undefined, 10);
    cut(true);
    start();
    await sleep(12000);
    const down = await call("GET", "/state");
    shot("6-no-internet");
    cut(false);
    const up = await until(async () => { const x = await call("GET", "/state"); return signedOut(x) && x; }, 60);
    await sleep(2000);
    shot("7-internet-back");
    check("opened without internet, Muse comes once it is back", !signedOut(down) && up && typeof up !== "string", { down: down.status, up: up?.status ?? up });
  }
} catch (e) {
  check("the checks ran to the end", false, String(e?.stack ?? e));
  shot("x-error");
} finally {
  app?.kill();
}
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
