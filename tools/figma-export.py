#!/usr/bin/env python3
"""Export the VLC Redesign Figma file for pixel-perfect work (W-011).

Writes into design/figma/ (relative to the repo root):
  file.json        full document tree (layout, fills, text styles, effects)
  png/<id>.png     1x render of every top-level frame, component and component set
  index.json       node id -> name, type, size, png path

Reads the Figma personal access token (scope: File content, read-only) from
$FIGMA_TOKEN, $FIGMA_KEY, ~/.config/vlc2/figma-token, or FIGMA_KEY in ~/.env.
The token is never printed.
Uses about two Figma API calls (file + one batched render), so it fits the
Starter plan's low REST limits. Standard library only.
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


def get(url: str, tok: str | None) -> bytes:
    headers = {"X-Figma-Token": tok} if tok else {}
    for attempt in range(5):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=300) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code == 429 and attempt < 4:
                wait = int(e.headers.get("Retry-After", "60"))
                print(f"rate limited, retrying in {wait}s", file=sys.stderr)
                time.sleep(wait)
                continue
            body = e.read()[:300].decode(errors="replace")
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


def main() -> None:
    tok = token()
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "png").mkdir(exist_ok=True)

    file_json = OUT / "file.json"
    if file_json.exists() and "--refresh" not in sys.argv:
        print(f"using cached {file_json.relative_to(ROOT)} (pass --refresh to refetch)")
        doc = json.loads(file_json.read_text())
    else:
        print("fetching file tree…")
        raw = get(f"{API}/files/{FILE_KEY}", tok)
        file_json.write_bytes(raw)
        doc = json.loads(raw)

    nodes: list = []
    for page in doc["document"]["children"]:
        for child in page.get("children", []):
            collect(child, 1, nodes)
    seen = set()
    nodes = [n for n in nodes if not (n["id"] in seen or seen.add(n["id"]))]
    print(f"{len(nodes)} nodes to render")

    todo = [n for n in nodes if not (OUT / "png" / f"{n['id'].replace(':', '-')}.png").exists()]
    for i in range(0, len(todo), BATCH):
        ids = ",".join(n["id"] for n in todo[i:i + BATCH])
        query = urllib.parse.urlencode({"ids": ids, "scale": 1, "format": "png", "use_absolute_bounds": "true"})
        print(f"rendering {min(i + BATCH, len(todo))}/{len(todo)}…")
        images = json.loads(get(f"{API}/images/{FILE_KEY}?{query}", tok)).get("images", {})
        for node_id, url in images.items():
            if url:
                (OUT / "png" / f"{node_id.replace(':', '-')}.png").write_bytes(get(url, None))
            else:
                print(f"  no render for {node_id}", file=sys.stderr)

    for n in nodes:
        n["png"] = f"png/{n['id'].replace(':', '-')}.png"
    (OUT / "index.json").write_text(json.dumps(nodes, indent=1, ensure_ascii=False))
    pngs = len(list((OUT / "png").glob("*.png")))
    print(f"done: {pngs} PNGs, index at {(OUT / 'index.json').relative_to(ROOT)}")


if __name__ == "__main__":
    main()
