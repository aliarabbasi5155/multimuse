// What both of our pages share: the app's state, colours and icons.
import { invoke } from "@tauri-apps/api/core";

export type Account = { id: string; name: string; color: string };
export type Status = { url?: string; title?: string; needsLogin?: boolean };
export type Settings = {
  notifications: boolean;
  notification_preview: boolean;
  control_api: boolean;
  control_port: number;
};
export type Panes = { mode: string; ids: string[]; focus: number };
export type State = {
  accounts: Account[];
  current: string | null;
  panes: Panes;
  avatars: Record<string, string>;
  layouts: { id: string; name: string }[];
  status: Record<string, Status>;
  unread: Record<string, number>;
  overlay: boolean;
  settings: Settings;
  version: string;
  dev: boolean;
  platform: string;
};

export const PALETTE = ["#8b7cff", "#ff7a7a", "#2ec4b6", "#ffba49", "#4f8cff", "#f06292", "#3ddc97", "#a77bff"];

export const getState = () => invoke<State>("state");

export const colorOf = (a: Account, i: number) => a.color || PALETTE[i % PALETTE.length];

export const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);

const svg = (body: string) =>
  `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;

export const ICONS = {
  plus: svg('<path d="M12 5v14M5 12h14"/>'),
  gear: svg(
    '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>',
  ),
  back: svg('<path d="M19 12H5M12 19l-7-7 7-7"/>'),
  forward: svg('<path d="M5 12h14M12 5l7 7-7 7"/>'),
  reload: svg('<path d="M21 12a9 9 0 1 1-2.6-6.4L21 8"/><path d="M21 3v5h-5"/>'),
  home: svg('<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z"/>'),
  close: svg('<path d="M18 6 6 18M6 6l12 12"/>'),
  bell: svg('<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.9 1.9 0 0 0 3.4 0"/>'),
  lock: svg('<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>'),
  layout: svg('<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M12 4v16"/>'),
  layers: svg('<path d="m12 2 10 5-10 5L2 7z"/><path d="m2 17 10 5 10-5M2 12l10 5 10-5"/>'),
};

/** The MultiMuse mark: three overlapping account circles. */
export const LOGO = `<svg viewBox="0 0 64 64" width="56" height="56"><circle cx="32" cy="24" r="13" fill="#8b7cff" opacity=".95"/><circle cx="23" cy="39" r="13" fill="#ff7a7a" opacity=".9"/><circle cx="41" cy="39" r="13" fill="#2ec4b6" opacity=".9"/></svg>`;

/** An account's face: its own Muse avatar (live) when known, else its initial on its colour. */
export function face(a: Account, i: number, avatars: Record<string, string>): string {
  const img = avatars[a.id];
  return img
    ? `<img class="face" data-face="${esc(a.id)}" src="${img}" alt="" />`
    : `<span class="initial" data-face="${esc(a.id)}">${esc(a.name.slice(0, 1).toUpperCase())}</span>`;
}

/** Puts a new avatar frame into every face of that account on the page. */
export function updateFace(account: string, img: string) {
  document.querySelectorAll<HTMLElement>(`[data-face="${CSS.escape(account)}"]`).forEach((el) => {
    if (el instanceof HTMLImageElement) el.src = img;
    else el.outerHTML = `<img class="face" data-face="${esc(account)}" src="${img}" alt="" />`;
  });
}
