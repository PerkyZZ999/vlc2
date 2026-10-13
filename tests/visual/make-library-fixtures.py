#!/usr/bin/env python3
"""Build the fixtures of the `Library` scene from the Figma export.

Reads the grid of screen 970:2703 in design/figma/file.json and writes
tests/visual/fixtures/library/: one 632x356 (2x) thumbnail per card, cropped from the
card's image fill the way Figma does (FILL = centred cover, STRETCH = the
fill's own scale and offset), and library.json with titles and watch progress.
Needs Pillow.
"""

import json
import math
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
FIGMA = ROOT / "design" / "figma"
OUT = ROOT / "tests" / "visual" / "fixtures" / "library"
GRID = "6841:14980"
SIZE = (632, 356)


def find(node: dict, node_id: str) -> dict | None:
    if node.get("id") == node_id:
        return node
    for child in node.get("children", []):
        if found := find(child, node_id):
            return found
    return None


def thumbnail(fill: dict, back: tuple, box: dict) -> Image.Image:
    source = Image.open(next((FIGMA / "images").glob(fill["imageRef"] + ".*"))).convert("RGB")
    w, h = box["width"], box["height"]
    if fill["scaleMode"] == "STRETCH":
        # imageTransform maps the node's unit square to the image's unit square.
        (sx, _, tx), (_, sy, ty) = fill["imageTransform"]
        crop = (tx * source.width, ty * source.height, (tx + sx) * source.width, (ty + sy) * source.height)
    else:
        scale = min(source.width / w, source.height / h)
        left, top = (source.width - w * scale) / 2, (source.height - h * scale) / 2
        crop = (left, top, left + w * scale, top + h * scale)
    # A STRETCH crop may reach past the picture; the frame's own colour shows there.
    margin = math.ceil(max(0, -crop[0], -crop[1], crop[2] - source.width, crop[3] - source.height))
    canvas = Image.new("RGB", (source.width + 2 * margin, source.height + 2 * margin), back)
    canvas.paste(source, (margin, margin))
    return canvas.resize(SIZE, Image.Resampling.LANCZOS, box=tuple(v + margin for v in crop))


def main() -> None:
    grid = find(json.loads((FIGMA / "file.json").read_text())["document"], GRID)
    OUT.mkdir(parents=True, exist_ok=True)
    items = []
    for index, card in enumerate(grid["children"]):
        frame, label = card["children"]
        fill = next(paint for paint in reversed(frame["fills"]) if paint["type"] == "IMAGE" and paint.get("visible", True))
        name = f"{index:02}.png"
        colour = next(paint["color"] for paint in frame["fills"] if paint["type"] == "SOLID")
        back = tuple(round(colour[k] * 255) for k in "rgb")
        thumbnail(fill, back, frame["absoluteBoundingBox"]).save(OUT / name)
        bar = frame.get("children") or []
        items.append({
            "title": label["characters"],
            "thumbnail": f"library/{name}",
            "progress": bar[0]["absoluteBoundingBox"]["width"] / frame["absoluteBoundingBox"]["width"] if bar else 0,
        })
    (OUT / "library.json").write_text(json.dumps(items, indent=1))
    print(f"{len(items)} cards -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
