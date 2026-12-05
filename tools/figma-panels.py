#!/usr/bin/env python3
"""Generate the player's settings panels from the Figma export.

Reads the "video settings", "audio settings" and "subtitle settings" variants
of the `Controls` set in design/figma/file.json and writes
crates/vlc2-app/qml/Vlc2/Ui/player/PanelData.js:

  panels    { video | audio | subtitle: { height, items, footer } }
  sections  { video | audio: { <expander's section>: { height, collapse, items } } }

`items` scroll under the tabs (y from the top of the scrolling area), `footer`
stays at the bottom of the panel (y from the panel's top). Each item is a
text, divider, field, toggle, segments, slider, dropdown, expander, link or button,
placed as in Figma. Controls carry `key`: `panel/section/label`.

`sections` are the opened "Expand Settings" rows that Figma draws as their own
component sets ("Video - Essential", "Audio - Compressor Settings", ...): the
items below the "Collapse Settings" header, placed from the section's top left.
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
        # The value a "Frame 60" row shows at its right, for the slider under it.
        self.pending_value = None

    def box(self, node: dict) -> dict:
        b = node["absoluteBoundingBox"]
        return {
            "x": round(b["x"] - self.origin["x"], 3),
            "y": round(b["y"] - self.origin["y"], 3),
            "w": round(b["width"], 3),
            "h": round(b["height"], 3),
        }

    def key(self) -> str:
        return self.key_for(self.label)

    def key_for(self, label: str) -> str:
        key = "/".join(slug(part) for part in (self.name, self.section, label))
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
        elif kind == "VECTOR" and node["absoluteBoundingBox"]["height"] == 0 and node["absoluteBoundingBox"]["width"] >= 360:
            at = self.box(node)
            # A rule across the whole panel keeps the old full-width item, so the closed
            # panel still matches its visual case. A shorter rule (inside an opened section) keeps its box.
            item = {"type": "divider", "y": at["y"]}
            if at["w"] < 390:
                item["x"] = at["x"]
                item["w"] = at["w"]
            self.items.append(item)
        elif name == "Frame 60" and [c["type"] for c in node["children"]] == ["TEXT", "TEXT"]:
            label, value = node["children"]
            self.walk(label)
            self.pending_value = self.text(value)
        elif (
            kind == "FRAME"
            and len(node.get("children", [])) == 2
            and node["children"][0].get("name") == "Frame 60"
            and named(node["children"][1], "Frame 21")
        ):
            # A labelled bar (equalizer bands, compressor): the name sits above the track.
            # Before the bare track, which would otherwise swallow every ancestor of Frame 21.
            self.label = texts(node["children"][0])[0]["characters"]
            self.walk(node["children"][0])
            self.bar(node["children"][1])
        elif kind == "FRAME" and any(child.get("name") == "Frame 21" for child in node.get("children", [])):
            self.bar(node)
        elif kind == "FRAME" and fill(node) == "#090909" and [c["type"] for c in node["children"]] == ["TEXT", "TEXT"]:
            label, value = node["children"]
            self.label = label["characters"]
            self.items.append({"type": "field", "key": self.key(), **self.box(node), "text": self.text(value), "label": self.text(label)})
        elif kind == "FRAME" and any(c["type"] == "TEXT" and c["characters"].startswith("#") for c in node["children"]) \
                and any(c["type"] == "RECTANGLE" for c in node["children"]):
            value = next(c for c in node["children"] if c["type"] == "TEXT")
            swatch = next(c for c in node["children"] if c["type"] == "RECTANGLE")
            self.items.append({"type": "field", "key": self.key(), **self.box(node), "text": self.text(value),
                               "swatch": {**self.box(swatch), "color": fill(swatch)}})
        elif name == "Icon Wrapper" and any(self.icon_name(i).startswith("link") for i in self.icons(node)):
            icon = self.icons(node)[0]
            self.items.append({"type": "link", "key": self.key_for("link"), **self.box(node), "icon": {**self.box(icon), "name": self.icon_name(icon)}})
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
            self.items.append({"type": "expander", **self.box(node), "text": self.text(texts(node)[0]), "chevron": self.chevron(node),
                               "section": slug(self.label)})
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

    def bar(self, node: dict) -> None:
        """A slider drawn as a bar with a handle (the compressor's), with its value at the right of the row above."""
        track = named(node, "Frame 21")
        _, handle = track["children"]
        at, handle_at = self.box(track), self.box(handle)
        self.add_slider({
            "type": "slider",
            "style": "bar",
            "key": self.key().split("#")[0],
            **at,
            "value": round((handle_at["x"] - at["x"] - 2) / (at["w"] - 4 - handle_at["w"]), 4),
            "centred": False,
            "ticks": [],
            "labels": [],
        })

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
        self.add_slider(item)

    def add_slider(self, item: dict) -> None:
        """Adds a slider with the value text read from the row above, if any."""
        if self.pending_value:
            item["valueText"] = self.pending_value
        self.pending_value = None
        self.items.append(item)


def section_sets(file: dict) -> dict:
    """The "Video - ..." and "Audio - ..." component sets by panel and section slug."""
    found = {}
    for page in file["document"]["children"]:
        for node in page["children"]:
            kind, _, title = node["name"].partition(" - ")
            if node["type"] == "COMPONENT_SET" and kind in ("Video", "Audio"):
                found[(kind.lower(), slug(title.removesuffix(" Settings")))] = node
    return found


def section(name: str, title: str, component_set: dict, components: dict) -> dict:
    expanded = next(v for v in component_set["children"] if v["name"] == "Property 1=expanded")
    header, *rows = expanded["children"]
    walker = Panel(name, expanded["absoluteBoundingBox"], components)
    walker.section = title
    for row in rows:
        walker.walk(row)
    collapse = walker.text(texts(header)[0])
    return {
        "height": round(expanded["absoluteBoundingBox"]["height"], 3),
        "collapse": {"text": collapse, "chevron": walker.chevron(header)},
        "items": walker.items,
    }


def main() -> None:
    file = json.loads(FILE_JSON.read_text())
    sets = section_sets(file)
    panels = {}
    sections = {}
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
        for expander in (item for item in body.items if item["type"] == "expander"):
            component_set = sets.get((name, expander["section"]))
            if component_set:
                sections.setdefault(name, {})[expander["section"]] = section(name, expander["section"], component_set, file["components"])
        panels[name] = {
            "height": round(top["height"], 3),
            "footerY": round(footer["absoluteBoundingBox"]["y"] - top["y"], 3),
            "items": body.items,
            "footer": foot.items,
        }
    OUT.write_text(
        "// Generated by tools/figma-panels.py from the Figma export; do not edit.\n.pragma library\n\n"
        f"const panels = {json.dumps(panels, indent=1, ensure_ascii=False)}\n\n"
        f"const sections = {json.dumps(sections, indent=1, ensure_ascii=False)}\n"
    )
    for name, panel in panels.items():
        kinds = {}
        for item in panel["items"] + panel["footer"]:
            kinds[item["type"]] = kinds.get(item["type"], 0) + 1
        print(name, kinds)
    for name, found in sections.items():
        for title, part in found.items():
            print(name, title, part["height"], [item.get("key", item["type"]) for item in part["items"] if item["type"] != "text"])


if __name__ == "__main__":
    main()
