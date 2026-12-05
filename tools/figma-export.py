#!/usr/bin/env python3
"""Export the VLC Redesign Figma file for pixel-perfect work (W-011).

Writes into design/figma/ (relative to the repo root):
  file.json        full document tree (layout, fills, text styles, effects, vector paths)
  png/<id>.png     1x render of every top-level frame, component and component set
  png@2x/<id>.png  2x render of the same nodes (HiDPI references)
  svg/<id>.svg     vector export of every component (icons, shapes)
  images/<ref>.*   every image fill used in the file (photos, artwork)
  variables.json   local variables, when the plan allows it (Enterprise only)
  index.json       node id -> name, type, size, file paths

Reads the Figma personal access token (scope: File content, read-only) from
$FIGMA_TOKEN, $FIGMA_KEY, ~/.config/vlc2/figma-token, or FIGMA_KEY in ~/.env.
The token is never printed.
Uses a handful of Figma API calls (file, batched renders, image fills), so it
fits the Starter plan's REST limits; short 429 waits are retried, long ones skip
that step. Re-running asks only for what is missing: files on disk, nodes Figma
returned no render for (no-render.json) and, with the cached tree, the image
fills and variables calls are skipped; --refresh asks again. Standard library only.
"""

import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

FILE_KEY = "vu6RUz6qSWnc4OBdycLgy3"
API = "https://api.figma.com/v1"
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "design" / "figma"
RENDER_TYPES = {"FRAME", "COMPONENT", "COMPONENT_SET", "SECTION", "GROUP", "INSTANCE"}
BATCH = 100
MAX_WAIT = 300


class RateLimited(Exception):
    """Figma asked for a wait longer than MAX_WAIT seconds."""


def token() -> str:
    for var in ("FIGMA_TOKEN", "FIGMA_KEY"):
        if os.environ.get(var):
            return os.environ[var].strip()
    path = Path.home() / ".config" / "vlc2" / "figma-token"
    if path.exists():
        return path.read_text().strip()
    dotenv = Path.home() / ".env"
    if dotenv.exists():
        for line in dotenv.read_text().splitlines():
            line = line.strip().removeprefix("export ").strip()
            key, sep, value = line.partition("=")
            if sep and key.strip() in ("FIGMA_KEY", "FIGMA_TOKEN"):
                value = value.split(" #")[0].strip().strip("'\"")
                if value:
                    return value
    sys.exit("no Figma token: set FIGMA_TOKEN/FIGMA_KEY, or add FIGMA_KEY to ~/.env")


def get(url: str, tok: str | None, optional: bool = False) -> bytes | None:
    headers = {"X-Figma-Token": tok} if tok else {}
    for attempt in range(5):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=300) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code == 429 and attempt < 4:
                wait = int(e.headers.get("Retry-After", "60"))
                if wait > MAX_WAIT:
                    raise RateLimited(f"{url.split('?')[0]}: rate limited for {wait}s") from None
                print(f"rate limited, retrying in {wait}s", file=sys.stderr)
                time.sleep(wait)
                continue
            body = e.read()[:300].decode(errors="replace")
            if optional:
                print(f"skipped {url.split('?')[0]}: HTTP {e.code}", file=sys.stderr)
                return None
            sys.exit(f"HTTP {e.code} for {url.split('?')[0]}: {body}")
    sys.exit("gave up after repeated rate limits")


def collect(node: dict, depth: int, out: list) -> None:
    """Top-level nodes of each page, plus every component and component set."""
    kind = node.get("type")
    if (depth == 1 and kind in RENDER_TYPES) or kind in {"COMPONENT", "COMPONENT_SET"}:
        box = node.get("absoluteBoundingBox") or {}
        out.append({
            "id": node["id"],
            "name": node.get("name", ""),
            "type": kind,
            "width": box.get("width"),
            "height": box.get("height"),
        })
    for child in node.get("children", []):
        collect(child, depth + 1, out)


def no_render() -> dict:
    path = OUT / "no-render.json"
    return json.loads(path.read_text()) if path.exists() and "--refresh" not in sys.argv else {}


def render(tok: str, folder: str, fmt: str, scale: int, nodes: list) -> None:
    out = OUT / folder
    out.mkdir(exist_ok=True)
    skip = no_render()
    empty = set(skip.get(folder, []))
    todo = [n for n in nodes if n["id"] not in empty and not (out / f"{n['id'].replace(':', '-')}.{fmt}").exists()]
    for i in range(0, len(todo), BATCH):
        ids = ",".join(n["id"] for n in todo[i:i + BATCH])
        query = urllib.parse.urlencode({"ids": ids, "scale": scale, "format": fmt, "use_absolute_bounds": "true"})
        print(f"{folder}: rendering {min(i + BATCH, len(todo))}/{len(todo)}…")
        images = json.loads(get(f"{API}/images/{FILE_KEY}?{query}", tok)).get("images", {})
        for node_id, url in images.items():
            if url:
                (out / f"{node_id.replace(':', '-')}.{fmt}").write_bytes(get(url, None))
            else:
                print(f"  no {fmt} render for {node_id}", file=sys.stderr)
                empty.add(node_id)
        skip[folder] = sorted(empty)
        (OUT / "no-render.json").write_text(json.dumps(skip, indent=1))


def image_fills(tok: str) -> None:
    # The fills belong to the cached tree, so once some are on disk the list call is spent for nothing.
    if "--refresh" not in sys.argv and list((OUT / "images").glob("*")):
        return
    print("fetching image fills…")
    fills = json.loads(get(f"{API}/files/{FILE_KEY}/images", tok)).get("meta", {}).get("images", {})
    (OUT / "images").mkdir(exist_ok=True)
    for ref, url in fills.items():
        if url and not list((OUT / "images").glob(f"{ref}.*")):
            data = get(url, None)
            ext = "png" if data[:4] == b"\x89PNG" else "jpg" if data[:2] == b"\xff\xd8" else "gif" if data[:3] == b"GIF" else "bin"
            (OUT / "images" / f"{ref}.{ext}").write_bytes(data)


def variables(tok: str) -> None:
    if "--refresh" not in sys.argv:  # Enterprise-only endpoint; it refuses this file's plan.
        return
    data = get(f"{API}/files/{FILE_KEY}/variables/local", tok, optional=True)
    if data:
        (OUT / "variables.json").write_bytes(data)


def main() -> None:
    tok = token()
    OUT.mkdir(parents=True, exist_ok=True)

    file_json = OUT / "file.json"
    if file_json.exists() and "--refresh" not in sys.argv:
        print(f"using cached {file_json.relative_to(ROOT)} (pass --refresh to refetch)")
        doc = json.loads(file_json.read_text())
    else:
        print("fetching file tree…")
        raw = get(f"{API}/files/{FILE_KEY}?geometry=paths", tok)
        file_json.write_bytes(raw)
        doc = json.loads(raw)

    nodes: list = []
    for page in doc["document"]["children"]:
        for child in page.get("children", []):
            collect(child, 1, nodes)
    seen = set()
    nodes = [n for n in nodes if not (n["id"] in seen or seen.add(n["id"]))]
    print(f"{len(nodes)} nodes to render")

    steps = [
        lambda: render(tok, "png", "png", 1, nodes),
        lambda: image_fills(tok),
        lambda: variables(tok),
        lambda: render(tok, "svg", "svg", 1, [n for n in nodes if n["type"] == "COMPONENT"]),
        lambda: render(tok, "png@2x", "png", 2, nodes),
    ]
    for step in steps:
        try:
            step()
        except RateLimited as e:
            print(f"skipped {e}", file=sys.stderr)

    for n in nodes:
        stem = n["id"].replace(":", "-")
        n["png"] = f"png/{stem}.png"
        n["png2x"] = f"png@2x/{stem}.png"
        if n["type"] == "COMPONENT":
            n["svg"] = f"svg/{stem}.svg"
    (OUT / "index.json").write_text(json.dumps(nodes, indent=1, ensure_ascii=False))
    count = lambda d, g: len(list((OUT / d).glob(g))) if (OUT / d).exists() else 0
    print(f"done: {count('png', '*.png')} PNG, {count('png@2x', '*.png')} PNG@2x, "
          f"{count('svg', '*.svg')} SVG, {count('images', '*')} image fills, "
          f"variables {'saved' if (OUT / 'variables.json').exists() else 'unavailable'}; "
          f"index at {(OUT / 'index.json').relative_to(ROOT)}")


if __name__ == "__main__":
    main()
