#!/usr/bin/env python3
"""Build the fixtures of the `Library` scene from the Figma export.

Reads the grid of screen 970:2703, the list of screen 970:3792 and the shelves
of the Home screen 6261:15078 in design/figma/file.json and writes tests/visual/fixtures/library/:
one 2x picture per card, cropped from the card's image fill the way Figma does (FILL = centred cover, STRETCH = the
fill's own scale and offset), and library.json / list.json / home.json with titles and watch progress.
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
LIST = "6841:16096"
PLAYING_MARK = "999:4802"
MINI_PLAYER_PICTURE = "970:3056"
HOME_WATCHING, HOME_LISTENING, HOME_FOLDERS = "6272:13818", "6272:13897", "6284:13940"
SIZE = (632, 356)


def find(node: dict, node_id: str) -> dict | None:
    if node.get("id") == node_id:
        return node
    for child in node.get("children", []):
        if found := find(child, node_id):
            return found
    return None


def rgb(color: dict) -> tuple:
    return tuple(round(color[k] * 255) for k in "rgb")


def thumbnail(fill: dict, back: tuple, box: dict, size: tuple) -> Image.Image:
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
    return canvas.resize(size, Image.Resampling.LANCZOS, box=tuple(v + margin for v in crop))


def cards(shelf: dict, size: tuple, prefix: str) -> list:
    """Fixture entries for the cards of a Figma shelf frame, pictures written at twice `size`."""
    items = []
    for index, card in enumerate(shelf["children"]):
        frame, label = card["children"][0], card["children"][1]
        texts = [label] if label["type"] == "TEXT" else label["children"]
        solids = [rgb(p["color"]) for p in frame["fills"] if p["type"] == "SOLID" and p.get("opacity", 1) == 1]
        images = [p for p in frame["fills"] if p["type"] == "IMAGE" and p.get("visible", True)]
        entry = {"title": texts[0]["characters"], "progress": 0}
        picture = OUT / f"{prefix}{index:02}.png"
        if images:
            thumbnail(images[-1], solids[0], frame["absoluteBoundingBox"], size).save(picture)
        elif len(solids) > 1:
            # A second solid fill stands in for a picture (a black still on the Home screen).
            Image.new("RGB", size, solids[-1]).save(picture)
        if images or len(solids) > 1:
            entry["thumbnail"] = f"library/{picture.name}"
        if len(texts) > 1:
            entry["subtitle"] = texts[1]["characters"]
        bars = [child for child in frame.get("children", []) if child["type"] == "RECTANGLE"]
        if bars:
            entry["progress"] = bars[0]["absoluteBoundingBox"]["width"] / frame["absoluteBoundingBox"]["width"]
        items.append(entry)
    return items


def rows(listing: dict) -> list:
    """Fixture entries for the `media` rows of the Figma list view."""
    marks = [n["absoluteBoundingBox"] for n in listing["children"] if n.get("componentId") == PLAYING_MARK]
    items = []
    for index, row in enumerate(n for n in listing["children"] if n["name"] == "media"):
        frame, label = row["children"][0]["children"][0]["children"][0], row["children"][1]
        box = frame["absoluteBoundingBox"]
        images = [p for p in frame["fills"] if p["type"] == "IMAGE" and p.get("visible", True)]
        thumbnail(images[-1], rgb(frame["fills"][0]["color"]), box, (64, 64)).save(OUT / f"r{index:02}.png")
        bars = [child for child in frame.get("children", []) if child["type"] == "RECTANGLE"]
        items.append({
            "title": label["characters"],
            "thumbnail": f"library/r{index:02}.png",
            "progress": bars[0]["absoluteBoundingBox"]["width"] / box["width"] if bars else 0,
            "playing": any(box["x"] <= m["x"] < box["x"] + box["width"] and box["y"] <= m["y"] < box["y"] + box["height"] for m in marks),
        })
    return items


def main() -> None:
    document = json.loads((FIGMA / "file.json").read_text())["document"]
    OUT.mkdir(parents=True, exist_ok=True)
    grid = cards(find(document, GRID), SIZE, "")
    (OUT / "library.json").write_text(json.dumps(grid, indent=1))
    listing = rows(find(document, LIST))
    (OUT / "list.json").write_text(json.dumps(listing, indent=1))
    still = find(document, MINI_PLAYER_PICTURE)
    image = next(p for p in still["fills"] if p["type"] == "IMAGE")
    thumbnail(image, rgb(still["fills"][0]["color"]), still["absoluteBoundingBox"], (750, 422)).save(OUT / "mini.png")
    home = {
        "watching": cards(find(document, HOME_WATCHING), SIZE, "w"),
        "listening": cards(find(document, HOME_LISTENING), (400, 400), "l"),
        "folders": cards(find(document, HOME_FOLDERS), (400, 400), "f"),
    }
    (OUT / "home.json").write_text(json.dumps(home, indent=1))
    print(f"{len(grid)} grid cards, {len(listing)} list rows, {sum(map(len, home.values()))} home cards -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
