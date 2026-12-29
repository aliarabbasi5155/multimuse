#!/usr/bin/env node
// Does Muse's site still have what MultiMuse relies on? For maintainers: run it daily, so a change on Muse's side
// is noticed before users report it. No dependencies (Node 18+).
//
//   node scripts/muse-check.mjs            # check, print, exit 1 on a problem
//   node scripts/muse-check.mjs --notify   # also a macOS notification on a problem
//
// 1. Without signing in: https://muse.ai/ answers MultiMuse's browser identity, and its sign-in page still has the
//    marks and the text MultiMuse uses to see that an account is signed out and to keep that page clean.
// 2. Signed in: through the local control API of a running MultiMuse (Settings → Developers → Local control API),
//    each account's page is checked the way the app itself checks it (bridge.js, `compat`): the message box, the
//    sign-in text, and the data-message-role / data-message-id marks that reply notifications read.
//    Skipped when no MultiMuse with the control API is running.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir, platform } from "node:os";
import { join } from "node:path";

const UA =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
const SIGN_IN_TEXT = "Log in or create an account";
// The sign-in form and the page around it, as bridge.js finds them (in every language).
const AUTH = "native-auth-access-pane";
const LANDING = "landing-hero-title";
const problems = [];
const lines = [];
const ok = (m) => lines.push(`ok    ${m}`);
const bad = (m) => (problems.push(m), lines.push(`FAIL  ${m}`));
const skip = (m) => lines.push(`skip  ${m}`);

async function publicChecks() {
  const res = await fetch("https://muse.ai/", { headers: { "User-Agent": UA } }).catch((e) => ({ ok: false, status: String(e) }));
  if (!res.ok) return bad(`muse.ai answers ${res.status} to MultiMuse's browser identity`);
  ok("muse.ai opens with MultiMuse's browser identity");
  const html = await res.text();
  const scripts = [...html.matchAll(/<script[^>]+src="([^"]+)"/g)].map((m) => new URL(m[1], "https://muse.ai/").href);
  if (html.includes(AUTH)) ok("the sign-in form carries its mark (sign-in state in every language)");
  else bad(`the sign-in form lost its mark (${AUTH}): signed-out accounts are recognised only in English, and the page shows uncleaned`);
  if (html.includes(LANDING)) ok("the page around the sign-in form can be cleaned");
  else bad(`the sign-in page changed (${LANDING} is gone): it shows uncleaned, as Muse made it`);
  let found = html.includes(SIGN_IN_TEXT);
  for (const src of scripts) {
    if (found) break;
    const js = await fetch(src, { headers: { "User-Agent": UA } }).then((r) => (r.ok ? r.text() : ""), () => "");
    found = js.includes(SIGN_IN_TEXT);
  }
  if (found) ok(`the sign-in page still says "${SIGN_IN_TEXT}"`);
  else bad(`the sign-in page no longer says "${SIGN_IN_TEXT}" (the fallback when the form's mark is gone)`);
}

/** The part both bridge copies share must be the same in both. */
function bridgeCopies() {
  const shared = (file) => /<shared: sign-in>[\s\S]*<\/shared: sign-in>/.exec(readFileSync(new URL(file, import.meta.url), "utf8"))?.[0];
  const a = shared("../src-tauri/src/bridge.js");
  if (a && a === shared("../mobile/android/app/src/main/assets/bridge.js")) ok("the shared part of the two bridge copies is the same");
  else bad("the two bridge.js copies differ in their shared part (<shared: sign-in>)");
}

// The same probe as bridge.js `compat`, run in each account's page.
const PROBE = `
  const composer = !!document.querySelector('textarea, [contenteditable="true"]');
  const signedOut = !composer && (!!document.querySelector('[data-testid="${AUTH}"]') || /${SIGN_IN_TEXT}/i.test(document.body ? document.body.innerText.slice(0, 4000) : ""));
  const marked = document.querySelectorAll('[data-message-role="assistant"][data-message-id]').length;
  const labelled = [...document.querySelectorAll(".sr-only")].some((e) => /^(User|Assistant) message:/i.test(e.textContent || ""));
  return { path: location.pathname, composer, signedOut, marked, labelled };
`;

/** The running MultiMuse apps with the control API on: [name, port, token]. */
function apps() {
  const base = platform() === "darwin" ? join(homedir(), "Library/Application Support") : join(homedir(), ".config");
  const found = [];
  for (const [name, id, port] of [["MultiMuse", "com.multimuse.desktop", 8162], ["MultiMuse Dev", "com.multimuse.dev", 8160]]) {
    try {
      const settings = JSON.parse(readFileSync(join(base, id, "settings.json"), "utf8"));
      if (!settings.control_api) continue;
      found.push([name, settings.control_port || port, readFileSync(join(base, id, "control-token"), "utf8").trim()]);
    } catch {
      /* not installed, or no control API */
    }
  }
  return found;
}

async function signedInChecks() {
  let checked = 0;
  for (const [name, port, token] of apps()) {
    const call = (method, path, body) =>
      fetch(`http://127.0.0.1:${port}${path}`, { method, body, headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(20000) }).then((r) => r.json());
    let state;
    try {
      state = await call("GET", "/state");
    } catch {
      continue; // not running
    }
    for (const a of state.accounts) {
      const r = await call("POST", `/eval/${encodeURIComponent(a.id)}`, PROBE).catch(() => null);
      const v = r?.ok ? r.value : null;
      if (!v) { skip(`${name} · ${a.name}: no answer from its page`); continue; }
      if (v.path !== "/") { skip(`${name} · ${a.name}: not on Muse's main page (${v.path})`); continue; }
      checked++;
      if (v.signedOut) { skip(`${name} · ${a.name}: signed out`); continue; }
      if (!v.composer) { bad(`${name} · ${a.name}: neither the message box nor the sign-in text: signed-in state can't be told`); continue; }
      if (v.marked) ok(`${name} · ${a.name}: signed in, ${v.marked} replies marked`);
      else if (v.labelled) bad(`${name} · ${a.name}: messages show but none carries data-message-role / data-message-id: reply notifications are broken`);
      else skip(`${name} · ${a.name}: signed in, no messages on the page to check`);
    }
  }
  if (!checked) skip("signed-in checks: no running MultiMuse with the control API (Settings → Developers)");
}

bridgeCopies();
await publicChecks();
await signedInChecks();
console.log(`Muse check ${new Date().toISOString()}\n${lines.join("\n")}`);
if (problems.length && process.argv.includes("--notify") && platform() === "darwin") {
  const text = `${problems.length} problem(s): ${problems[0]}`.replace(/["\\]/g, "'");
  execFileSync("osascript", ["-e", `display notification "${text}" with title "MultiMuse: Muse changed its site"`]);
}
process.exit(problems.length ? 1 : 0);
