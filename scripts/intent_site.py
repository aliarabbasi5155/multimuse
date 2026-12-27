#!/usr/bin/env python3
"""Build or serve an Astro Starlight docs site from a project's docs/intent/ folder.

Reads English pages (user/, flows/, developer/) and their fa/ Persian reading
copies, adds an auto-generated What changed page from git history and area
History sections (using zero model tokens), and serves the built site locally.

Usage:
    python3 intent_site.py [--root PATH] [--intent-dir PATH] stage [--title NAME]
    python3 intent_site.py [--root PATH] [--intent-dir PATH] build [--title NAME]
    python3 intent_site.py [--root PATH] [--intent-dir PATH] serve [--host 127.0.0.1] [--port 8135] [--title NAME]
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import intent_check as ic  # noqa: E402

SCRIPT_DIR = Path(__file__).resolve().parent


def _find_site_dir() -> Path:
    """The Starlight app: $INTENT_SITE_DIR, else the project's docs/site, else intent-system's."""
    if os.environ.get("INTENT_SITE_DIR"):
        return Path(os.environ["INTENT_SITE_DIR"]).resolve()
    for cand in (SCRIPT_DIR.parent / "docs" / "site", SCRIPT_DIR.parents[2] / "site"):
        if (cand / "package.json").is_file():
            return cand
    return SCRIPT_DIR.parent / "docs" / "site"


SITE_DIR = _find_site_dir()
DOCS_OUT = SITE_DIR / "src" / "content" / "docs"
PROJECT_META = SITE_DIR / ".project.json"
LAYER_ORDER = ("user", "flows", "developer")
MD_LINK_RE = re.compile(r"\[([^\]]+)\]\(([^)\s]+)\)")


def detect_intent_dir(root: Path, intent_dir: Path | None) -> Path:
    if intent_dir is not None:
        return intent_dir.resolve()
    direct = root / "docs" / "intent"
    if direct.is_dir():
        return direct.resolve()
    nested = sorted(p for p in root.glob("*/docs/intent") if p.is_dir())
    if len(nested) == 1:
        return nested[0].resolve()
    if nested:
        return nested[0].resolve()
    return direct.resolve()


def strip_front_matter(text: str) -> tuple[dict[str, str], str]:
    meta, _covers, end = ic.read_front_matter(text)
    if end >= 0:
        body = "\n".join(text.splitlines()[end + 1 :])
    else:
        body = text
    return meta, body


def extract_title(body: str, fallback: str) -> tuple[str, str]:
    lines = body.splitlines()
    in_fence = False
    for idx, line in enumerate(lines):
        stripped = line.strip()
        if stripped.startswith(("```", "~~~")):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if stripped.startswith("# "):
            title = stripped[2:].strip()
            rest = lines[:idx] + lines[idx + 1 :]
            if idx < len(rest) and not rest[idx].strip():
                rest = rest[:idx] + rest[idx + 1 :]
            return title or fallback, "\n".join(rest).lstrip("\n")
    return fallback, body


def route_for(dest_file: Path, docs_root: Path) -> str:
    rel = dest_file.relative_to(docs_root).with_suffix("")
    parts = list(rel.parts)
    if parts and parts[-1] == "index":
        parts = parts[:-1]
    return "/" + "/".join(parts) + ("/" if parts else "")


def rewrite_links(
    body: str,
    src_file: Path,
    src_to_dest: dict[Path, Path],
    docs_root: Path,
) -> str:
    """Rewrite markdown links outside fenced code blocks for Starlight routes."""
    out_lines: list[str] = []
    in_fence = False

    def replace_link(match: re.Match[str]) -> str:
        label, target = match.group(1), match.group(2)
        if target.startswith(("http://", "https://", "mailto:", "#")):
            return match.group(0)
        local, _, anchor = target.partition("#")
        if not local:
            return match.group(0)
        resolved = (src_file.parent / local).resolve()
        if resolved in src_to_dest:
            route = route_for(src_to_dest[resolved], docs_root)
            return f"[{label}]({route}{'#' + anchor if anchor else ''})"
        return label

    for line in body.splitlines():
        if line.strip().startswith(("```", "~~~")):
            in_fence = not in_fence
            out_lines.append(line)
            continue
        out_lines.append(line if in_fence else MD_LINK_RE.sub(replace_link, line))
    return "\n".join(out_lines)


def git_repos(root: Path) -> list[Path]:
    repos: list[Path] = []
    if (root / ".git").exists():
        repos.append(root)
    for child in sorted(root.iterdir()):
        if child.is_dir() and not child.name.startswith(".") and (child / ".git").exists():
            repos.append(child)
    return repos


def collect_commits(root: Path, limit_per_repo: int = 25) -> list[tuple[str, str, str, str]]:
    rows: list[tuple[str, str, str, str]] = []
    for repo in git_repos(root):
        out = ic.run_git(
            repo,
            "log",
            f"-n{limit_per_repo}",
            "--date=short",
            "--format=%ad|%h|%s",
        )
        for line in out.splitlines():
            parts = line.split("|", 2)
            if len(parts) != 3:
                continue
            date_s, sha, subject = parts
            if subject.startswith("docs: refresh Persian"):
                continue
            rows.append((date_s, repo.name, sha, subject))
    rows.sort(key=lambda r: (r[0], r[1], r[2]), reverse=True)
    return rows[:60]


def collect_history(folder: Path) -> list[tuple[str, str]]:
    entries: list[tuple[str, str]] = []
    if not folder.is_dir():
        return entries
    for page in sorted(folder.glob("*.md")):
        if page.name == "README.md":
            continue
        text = page.read_text(encoding="utf-8")
        _meta, body = strip_front_matter(text)
        hist = ic.section(body, "History")
        if not hist:
            continue
        area = ic.topic_of(page, body)
        for line in hist.splitlines():
            s = line.strip()
            if s.startswith("- "):
                entries.append((area, s[2:].strip()))
    return entries[:40]


def what_changed_pages(root: Path, intent_dir: Path, title: str) -> tuple[str, str]:
    commits = collect_commits(root)
    en_hist = collect_history(intent_dir / "developer")
    fa_hist = collect_history(intent_dir / "developer" / "fa")

    en_lines = [
        "---",
        'title: "What changed"',
        'description: "Recent commits and recorded area history"',
        "---",
        "",
        f"Recent code and doc changes across **{title}**, newest first.",
        "",
        "## Recent commits",
        "",
    ]
    if commits:
        for date_s, repo_name, sha, subject in commits:
            en_lines.append(f"- **{date_s}** · `{repo_name}` (`{sha}`) — {subject}")
    else:
        en_lines.append("- No git commits found.")
    if en_hist:
        en_lines += ["", "## Area history", ""]
        for area, item in en_hist:
            en_lines.append(f"- **{area}:** {item}")

    fa_lines = [
        "---",
        'title: "تغییرات اخیر"',
        'description: "آخرین تغییرات کد و تاریخچهٔ بخش‌ها"',
        "---",
        "",
        f"آخرین تغییرات کد و مستندات در **{title}** (از جدیدترین به قدیمی‌ترین).",
        "",
        "## آخرین کامیت‌ها",
        "",
    ]
    if commits:
        for date_s, repo_name, sha, subject in commits:
            fa_lines.append(f"- **{date_s}** · `{repo_name}` (`{sha}`) — {subject}")
    else:
        fa_lines.append("- کامیتی پیدا نشد.")
    if fa_hist:
        fa_lines += ["", "## تاریخچهٔ بخش‌ها", ""]
        for area, item in fa_hist:
            fa_lines.append(f"- **{area}:** {item}")

    return "\n".join(en_lines) + "\n", "\n".join(fa_lines) + "\n"


def home_pages(title: str, groups: list[str]) -> tuple[str, str]:
    links_en = [("What changed", "/what-changed/", "Recent commits and area history.")]
    links_fa = [("تغییرات اخیر", "/fa/what-changed/", "آخرین تغییرات کد و تاریخچهٔ بخش‌ها.")]
    labels = {
        "user": (
            ("User Guide", "/user/getting-started/", "Short, non-technical guides for end users."),
            (
                "راهنمای کاربر",
                "/fa/user/getting-started/",
                "راهنمای ساده و غیرفنی برای استفاده از سیستم.",
            ),
        ),
        "flows": (
            ("User Flows", "/flows/read-and-save/", "Step-by-step journeys across features."),
            ("مسیرهای کاربری", "/fa/flows/read-and-save/", "مسیر گام‌به‌گام کاربر در بخش‌های مختلف."),
        ),
        "developer": (
            ("Developer Docs", "/developer/", "Decisions, architecture, and area specs."),
            ("مستندات فنی", "/fa/developer/", "تصمیم‌ها، معماری و جزئیات هر بخش."),
        ),
    }
    for g in groups:
        if g in labels:
            en_item, fa_item = labels[g]
            links_en.append(en_item)
            links_fa.append(fa_item)

    en = "\n".join(
        [
            "---",
            f"title: {json.dumps(title + ' Docs')}",
            "---",
            "",
            f"Documentation for **{title}**.",
            "",
            *[f"- **[{lbl}]({href})** — {desc}" for lbl, href, desc in links_en],
            "",
        ]
    )
    fa = "\n".join(
        [
            "---",
            f"title: {json.dumps('مستندات ' + title)}",
            "---",
            "",
            f"مستندات پروژهٔ **{title}**.",
            "",
            *[f"- **[{lbl}]({href})** — {desc}" for lbl, href, desc in links_fa],
            "",
        ]
    )
    return en, fa


def stage(root: Path, intent_dir: Path, title: str) -> None:
    if DOCS_OUT.exists():
        shutil.rmtree(DOCS_OUT)
    DOCS_OUT.mkdir(parents=True, exist_ok=True)

    src_to_dest: dict[Path, Path] = {}
    items: list[tuple[Path, Path, bool]] = []
    present_groups: list[str] = []

    for layer in LAYER_ORDER:
        layer_dir = intent_dir / layer
        if not layer_dir.is_dir():
            continue
        en_pages = sorted(p for p in layer_dir.glob("*.md") if not ic.is_copy(p))
        if en_pages:
            present_groups.append(layer)
        for src in en_pages:
            name = "index.md" if src.name == "README.md" else src.name
            dest = DOCS_OUT / layer / name
            src_to_dest[src.resolve()] = dest
            items.append((src, dest, src.name == "README.md"))
        fa_dir = layer_dir / "fa"
        if fa_dir.is_dir():
            for src in sorted(fa_dir.glob("*.md")):
                name = "index.md" if src.name == "README.md" else src.name
                dest = DOCS_OUT / "fa" / layer / name
                src_to_dest[src.resolve()] = dest
                items.append((src, dest, src.name == "README.md"))

    for src, dest, is_readme in items:
        raw = src.read_text(encoding="utf-8")
        _meta, body = strip_front_matter(raw)
        fallback = src.stem.replace("-", " ").title()
        page_title, clean_body = extract_title(body, fallback)
        rewritten = rewrite_links(clean_body, src, src_to_dest, DOCS_OUT)
        fm = ["---", f"title: {json.dumps(page_title, ensure_ascii=False)}"]
        if is_readme:
            fm.append("sidebar:")
            fm.append("  order: 0")
        fm.append("---")
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text("\n".join(fm) + "\n\n" + rewritten.strip() + "\n", encoding="utf-8")

    # Adjust first link of each group on home page if README/getting-started isn't exact
    en_changed, fa_changed = what_changed_pages(root, intent_dir, title)
    (DOCS_OUT / "what-changed.md").write_text(en_changed, encoding="utf-8")
    (DOCS_OUT / "fa").mkdir(parents=True, exist_ok=True)
    (DOCS_OUT / "fa" / "what-changed.md").write_text(fa_changed, encoding="utf-8")

    en_home, fa_home = home_pages(title, present_groups)
    # Fix links if a group's first file differs
    for layer in present_groups:
        layer_files = sorted((DOCS_OUT / layer).glob("*.md"))
        if layer_files:
            first_route = route_for(layer_files[0], DOCS_OUT)
            if layer == "user":
                en_home = en_home.replace("/user/getting-started/", first_route)
                fa_home = fa_home.replace("/fa/user/getting-started/", f"/fa{first_route}")
            elif layer == "flows":
                en_home = en_home.replace("/flows/read-and-save/", first_route)
                fa_home = fa_home.replace("/fa/flows/read-and-save/", f"/fa{first_route}")

    (DOCS_OUT / "index.md").write_text(en_home, encoding="utf-8")
    (DOCS_OUT / "fa" / "index.md").write_text(fa_home, encoding="utf-8")

    PROJECT_META.write_text(
        json.dumps({"title": title, "groups": present_groups}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"staged {len(items)} doc page(s) + home + what-changed into {DOCS_OUT}")


def run_build() -> None:
    if not (SITE_DIR / "node_modules").is_dir():
        subprocess.run(["npm", "install", "--no-audit", "--no-fund"], cwd=SITE_DIR, check=True)
    subprocess.run(["npm", "run", "build"], cwd=SITE_DIR, check=True)


def _snapshot_tree(intent_dir: Path) -> dict[Path, tuple[int, int]]:
    snap: dict[Path, tuple[int, int]] = {}
    for p in intent_dir.rglob("*.md"):
        try:
            st = p.stat()
            snap[p] = (st.st_mtime_ns, st.st_size)
        except OSError:
            pass
    return snap


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", type=Path, default=Path.cwd(), help="project root")
    parser.add_argument("--intent-dir", type=Path, help="docs/intent path")
    sub = parser.add_subparsers(dest="cmd", required=True)
    for name in ("stage", "build", "serve"):
        p = sub.add_parser(name)
        p.add_argument("--title", help="site title (default: root folder name)")
        if name == "serve":
            p.add_argument("--host", default="127.0.0.1")
            p.add_argument("--port", type=int, default=8135)
            p.add_argument("--watch", action="store_true", help="rebuild on doc changes")
    args = parser.parse_args()
    root = args.root.resolve()
    intent_dir = detect_intent_dir(root, args.intent_dir)
    if not intent_dir.is_dir():
        print(f"intent_site: {intent_dir} not found", file=sys.stderr)
        return 1
    ic.configure(root, intent_dir)
    title = args.title or root.name.replace("-", " ").title()
    stage(root, intent_dir, title)
    if args.cmd == "stage":
        return 0
    run_build()
    if args.cmd == "serve":
        if not args.watch:
            os.chdir(SITE_DIR)
            os.execvp(
                "npx", ["npx", "astro", "preview", "--host", args.host, "--port", str(args.port)]
            )
        prev = _snapshot_tree(intent_dir)
        proc = subprocess.Popen(
            ["npx", "astro", "preview", "--host", args.host, "--port", str(args.port)],
            cwd=SITE_DIR,
        )
        try:
            while proc.poll() is None:
                time.sleep(3)
                cur = _snapshot_tree(intent_dir)
                if cur != prev:
                    prev = cur
                    try:
                        stage(root, intent_dir, title)
                        run_build()
                    except Exception as exc:  # noqa: BLE001
                        print(f"intent_site watch rebuild error: {exc}", file=sys.stderr)
        except KeyboardInterrupt:
            proc.terminate()
            proc.wait(timeout=10)
        return proc.returncode or 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
