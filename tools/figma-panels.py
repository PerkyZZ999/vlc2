#!/usr/bin/env python3
"""Generate the player's settings panels from the Figma export.

Reads the "video settings", "audio settings" and "subtitle settings" variants
of the `Controls` set in design/figma/file.json and writes
crates/vlc2-app/qml/Vlc2/Ui/player/PanelData.js:

  panels  { video | audio | subtitle: { height, items, footer } }

`items` scroll under the tabs (y from the top of the scrolling area), `footer`
stays at the bottom of the panel (y from the panel's top). Each item is a
text, divider, field, toggle, segments, slider, dropdown, expander or button,
placed as in Figma. Controls carry `key`: `panel/section/label`.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE_JSON = ROOT / "design" / "figma" / "file.json"
OUT = ROOT / "crates" / "vlc2-app" / "qml" / "Vlc2" / "Ui" / "player" / "PanelData.js"
VARIANTS = {"video": "498:2937", "audio": "536:1059", "subtitle": "763:1958"}
TOKENS = {"#969696": "fgA1", "#8F8F8F": "fgA2", "#6B6B6B": "fgA3", "#D37918": "accentMain", "#AB6314": "accentDim", "#404040": "fgA4"}
SELECTED = "#371F06"


def find(node: dict, node_id: str) -> dict | None:
    if node.get("id") == node_id:
        return node
    return next((found for child in node.get("children", []) if (found := find(child, node_id))), None)


def texts(node: dict) -> list:
    if node["type"] == "TEXT":
        return [node]
    return [text for child in node.get("children", []) if child.get("visible", True) for text in texts(child)]


def named(node: dict, name: str) -> dict | None:
    if node["name"] == name:
        return node
    return next((found for child in node.get("children", []) if (found := named(child, name))), None)


def fill(node: dict) -> str:
    for paint in node.get("fills", []):
        if paint["type"] == "SOLID" and paint.get("visible", True):
            return "#%02X%02X%02X" % tuple(round(paint["color"][k] * 255) for k in "rgb")
    return ""


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


class Panel:
    def __init__(self, name: str, origin: dict, components: dict):
        self.components = components
        self.name = name
        self.origin = origin
        self.items = []
        self.section = ""
        self.label = ""

    def box(self, node: dict) -> dict:
        b = node["absoluteBoundingBox"]
        return {
            "x": round(b["x"] - self.origin["x"], 3),
            "y": round(b["y"] - self.origin["y"], 3),
            "w": round(b["width"], 3),
            "h": round(b["height"], 3),
        }

    def key(self) -> str:
        key = "/".join(slug(part) for part in (self.name, self.section, self.label))
        repeats = sum(1 for item in self.items if item.get("key", "").split("#")[0] == key and item["type"] != "slider")
        return f"{key}#{repeats + 1}" if repeats else key

    def text(self, node: dict) -> dict:
        style = node["style"]
        at = self.box(node)
        return {"type": "text", "text": node["characters"], "x": at["x"], "y": at["y"], "size": style["fontSize"],
                "weight": style["fontWeight"], "color": TOKENS[fill(node)]}

    def walk(self, node: dict) -> None:
        if not node.get("visible", True):
            return
        name, kind = node["name"], node["type"]
        words = [t["characters"] for t in texts(node)]
        if kind == "TEXT":
            item = self.text(node)
            if item["size"] == 16:
                self.section = node["characters"]
            elif item["color"] == "fgA3" and item["size"] == 14 and item["x"] < 100:
                self.label = node["characters"]
            self.items.append(item)
        elif kind == "VECTOR" and node["absoluteBoundingBox"]["height"] == 0 and node["absoluteBoundingBox"]["width"] == 400:
            self.items.append({"type": "divider", "y": self.box(node)["y"]})
        elif name == "text_input":
            item = {"type": "field", "key": self.key(), **self.box(node), "text": self.text(texts(node)[0])}
            swatch = next((c for c in node["children"] if c["type"] == "RECTANGLE"), None)
            if swatch:
                item["swatch"] = {**self.box(swatch), "color": fill(swatch)}
            self.items.append(item)
        elif name == "Toggle":
            self.items.append({"type": "toggle", "key": self.key(), **self.box(node), "on": "ON" in words})
        elif name == "Values":
            options = [{**self.box(c), "text": self.text(texts(c)[0])} for c in node["children"]]
            selected = [i for i, c in enumerate(node["children"]) if fill(c) == SELECTED]
            self.items.append({"type": "segments", "key": self.key(), **self.box(node), "options": options, "selected": selected[0]})
        elif name == "wrapper" and named(node, "range"):
            self.slider(node)
        elif words == ["Expand Settings"] and abs(node["absoluteBoundingBox"]["width"] - 360) < 1:
            self.items.append({"type": "expander", **self.box(node), "text": self.text(texts(node)[0]), "chevron": self.chevron(node)})
        elif kind == "INSTANCE" and name == "Button":
            at = self.box(node)
            item = {"type": "button", "key": self.key(), **at, "text": self.text(texts(node)[0]), "filled": bool(fill(node))}
            icon = self.icons(node)[0]
            if at["x"] <= self.box(icon)["x"] < at["x"] + at["w"]:
                item["icon"] = {**self.box(icon), "name": self.icon_name(icon)}
            self.items.append(item)
        elif name == "EQ" or kind == "INSTANCE" and named(node, "option"):
            chip = any(fill(c) == "#191919" for c in node["children"])
            self.items.append({"type": "dropdown", "key": self.key(), **self.box(node), "text": self.text(texts(node)[0]), "chip": chip,
                               "chevron": self.chevron(node)})
        else:
            for child in node.get("children", []):
                self.walk(child)

    def icons(self, node: dict) -> list:
        found = [node] if node["type"] == "INSTANCE" and node["name"] == "Icon" else []
        return found + [icon for child in node.get("children", []) for icon in self.icons(child)]

    def icon_name(self, icon: dict) -> str:
        props = dict(part.split("=") for part in self.components[icon["componentId"]]["name"].split(", "))
        return props["name"] + ("" if props["direction"] == "default" else "-" + props["direction"])

    def chevron(self, node: dict) -> dict:
        icon = next(i for i in self.icons(node) if self.icon_name(i).startswith("chevron"))
        return {**self.box(icon), "name": self.icon_name(icon)}

    def slider(self, node: dict) -> None:
        track, thumb = named(node, "range"), named(node, "thumb")
        at, thumb_at = self.box(track), self.box(thumb)
        played = self.box(next(c for c in track["children"] if c["type"] == "RECTANGLE" and c["name"] != "thumb"))
        degrees = named(track, "degrees")
        item = {
            "type": "slider",
            "key": self.key().split("#")[0],
            **at,
            "value": round((thumb_at["x"] - at["x"]) / (at["w"] - thumb_at["w"]), 4),
            # The filled part runs from the left end, or from the middle for values around zero.
            "centred": abs(played["x"] - at["x"] - 2) > 1,
            "ticks": [round(self.box(t)["x"] - at["x"], 3) for t in degrees["children"]] if degrees else [],
            "labels": [self.text(t) for t in texts(node)],
        }
        self.items.append(item)


def main() -> None:
    file = json.loads(FILE_JSON.read_text())
    panels = {}
    for name, node_id in VARIANTS.items():
        variant = find(file["document"], node_id)
        panel = next(c for c in variant["children"] if c["absoluteBoundingBox"]["height"] > 100)
        _tabs, scroll, footer = panel["children"]
        top = panel["absoluteBoundingBox"]
        body = Panel(name, {"x": top["x"], "y": scroll["absoluteBoundingBox"]["y"]}, file["components"])
        body.walk(scroll)
        foot = Panel(name, top, file["components"])
        foot.section = "footer"
        for child in footer["children"]:
            foot.label = texts(child)[0]["characters"]
            foot.walk(child)
        keys = [item["key"] for item in body.items if "key" in item and item["type"] != "slider"]
        dupes = sorted({k for k in keys if keys.count(k) > 1})
        assert not dupes, f"duplicate keys in {name}: {dupes}"
        panels[name] = {
            "height": round(top["height"], 3),
            "footerY": round(footer["absoluteBoundingBox"]["y"] - top["y"], 3),
            "items": body.items,
            "footer": foot.items,
        }
    OUT.write_text(
        "// Generated by tools/figma-panels.py from the Figma export; do not edit.\n.pragma library\n\n"
        f"const panels = {json.dumps(panels, indent=1, ensure_ascii=False)}\n"
    )
    for name, panel in panels.items():
        kinds = {}
        for item in panel["items"] + panel["footer"]:
            kinds[item["type"]] = kinds.get(item["type"], 0) + 1
        print(name, kinds)


if __name__ == "__main__":
    main()
