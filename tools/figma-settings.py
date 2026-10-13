#!/usr/bin/env python3
"""Generate the settings pages from the Figma export.

Reads the "Settings - …" frames of design/figma/file.json and writes
crates/vlc2-app/qml/Vlc2/Ui/settings/SettingsData.js:

  groups  the sidebar: [{ label, categories: [{ label, icon }] }]
  frames  one entry per Figma frame id: { category, title, scroll, items }

`items` are the headings, rows, list boxes, toolbars (a search box with
buttons), the equalizer editor and "Advanced Options" bars of a page, top to
bottom, placed as in Figma relative to the page's top-left corner (240,70 in
the frame). A row carries its key in the settings file
(`category/section/label`), its label, whether it has an info icon, its opacity
when Figma dims it, and its control: toggle, dropdown, segments, choices, accents, field, file, button,
slider, color, or `custom` for the few one-off widgets.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE_JSON = ROOT / "design" / "figma" / "file.json"
OUT = ROOT / "crates" / "vlc2-app" / "qml" / "Vlc2" / "Ui" / "settings" / "SettingsData.js"
TOGGLE_ON = "536:1013"
ROW_WIDTH = 784
SELECTED = (0x37, 0x1F, 0x06)


def texts(node: dict) -> list:
    if node["type"] == "TEXT":
        return [node]
    return [text for child in node.get("children", []) for text in texts(child)]


def rgb(paint: dict) -> tuple:
    return tuple(round(paint["color"][k] * 255) for k in "rgb")


def hex_color(paint: dict) -> str:
    return "#%02X%02X%02X" % rgb(paint)


def fill(node: dict) -> dict | None:
    return next((p for p in node.get("fills", []) if p["type"] == "SOLID" and p.get("visible", True)), None)


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def find_named(node: dict, name: str) -> dict | None:
    if node["name"] == name:
        return node
    return next((found for child in node.get("children", []) if (found := find_named(child, name))), None)


def icon_name(component: dict) -> str:
    """Key of a variant of the Icon set, as tools/figma-icons.py names it, without its state."""
    props = dict(part.split("=") for part in component["name"].split(", "))
    name = props["name"].replace(" ", "-")
    if props.get("direction", "default") != "default":
        name += "-" + props["direction"]
    return name


class Page:
    def __init__(self, frame: dict, components: dict, category: str):
        self.components = components
        self.category = category
        self.section = ""
        column = frame["children"][1]["children"][1]["children"][0]
        self.origin = column["absoluteBoundingBox"]
        self.items = []
        self.walk(column)

    def place(self, node: dict) -> dict:
        box = node["absoluteBoundingBox"]
        return {
            "x": round(box["x"] - self.origin["x"], 3),
            "y": round(box["y"] - self.origin["y"], 3),
            "w": round(box["width"], 3),
            "h": round(box["height"], 3),
        }

    def walk(self, node: dict, opacity: float = 1.0) -> None:
        opacity *= node.get("opacity", 1.0)
        if node["type"] == "TEXT":
            self.section = node["characters"]
            self.items.append({"type": "heading", "text": node["characters"], **self.place(node)})
        elif node["name"] == "Frame 86" and abs(node["absoluteBoundingBox"]["width"] - ROW_WIDTH) < 1:
            self.items.append({"type": "list", **self.place(node)})
        elif node["name"] == "EQ" and abs(node["absoluteBoundingBox"]["width"] - ROW_WIDTH) < 1:
            self.equalizer(node)
        elif self.is_row(node):
            self.row(node, opacity)
        else:
            for child in node.get("children", []):
                self.walk(child, opacity)

    def equalizer(self, node: dict) -> None:
        """The band editor: a caption that opens or closes it and, open, one vertical slider per band."""
        at = self.place(node)
        caption, *rest = node["children"]
        items, ticks = [], []
        for band in rest[0]["children"] if rest else []:
            track, thumb = find_named(band, "range"), find_named(band, "thumb")
            box, thumb_box = track["absoluteBoundingBox"], thumb["absoluteBoundingBox"]
            label, value = texts(band)
            items.append({
                "label": label["characters"],
                "value": value["characters"],
                "x": self.place(band)["x"] - at["x"],
                "level": round(1 - (thumb_box["y"] - box["y"]) / (box["height"] - thumb_box["height"]), 4),
            })
            ticks = [
                round(tick["absoluteBoundingBox"]["y"] - box["y"], 3)
                for tick in find_named(track, "degrees")["children"]
                if tick.get("opacity", 1) > 0
            ]
        self.items.append({"type": "equalizer", "caption": texts(caption)[0]["characters"], "open": bool(rest), "bands": items, "ticks": ticks, **at})

    @staticmethod
    def is_row(node: dict) -> bool:
        children = node.get("children", [])
        return (
            node["type"] == "FRAME"
            and node.get("layoutMode") == "HORIZONTAL"
            and len(children) >= 2
            and abs(node["absoluteBoundingBox"]["width"] - ROW_WIDTH) < 1
            and bool(texts(children[0]))
        )

    def row(self, node: dict, opacity: float) -> None:
        head, *controls = node["children"]
        label = texts(head)[0]
        if label["characters"] == "Advanced Options":
            chevron = self.components[controls[0]["componentId"]]["name"]
            self.items.append({"type": "advanced", "expanded": "direction=down" in chevron, **self.place(node)})
            return
        if head["name"] == "Frame 86":
            # A search box with buttons beside it instead of a labelled control.
            buttons = [{"text": texts(b)[0]["characters"], **self.place(b)} for b in controls[0]["children"]]
            field = {"placeholder": label["characters"], **self.place(head)}
            self.items.append({"type": "toolbar", "field": field, "buttons": buttons, **self.place(node)})
            return
        info = next((c for c in head.get("children", []) if c["type"] == "INSTANCE"), None)
        key = "/".join(slug(part) for part in (self.category, self.section, label["characters"]))
        # Figma repeats a label here and there ("Last.fm username" twice): number the repeats.
        repeats = sum(1 for item in self.items if item.get("key", "").split("#")[0] == key)
        if repeats:
            key += f"#{repeats + 1}"
        item = {"type": "row", "key": key, "label": label["characters"], "labelY": self.place(label)["y"], **self.place(node)}
        if info:
            item["infoX"] = self.place(info)["x"]
        if opacity < 1:
            # Figma dims rows that depend on a switch that is off.
            item["opacity"] = round(opacity, 3)
        item["control"] = self.control(controls)
        self.items.append(item)

    def control(self, nodes: list) -> dict:
        node = nodes[0]
        name, kind, at = node["name"], node["type"], self.place(node)
        words = [t["characters"] for t in texts(node)]
        if name == "Toggle":
            return {"type": "toggle", "on": node["componentId"] == TOGGLE_ON, **at}
        if name == "Dropdown" or find_named(node, "option"):
            return {"type": "dropdown", "value": words[0] if words else "", **at}
        if name == "Values" and node.get("layoutMode") == "VERTICAL":
            # Stacked choices; one may end in a small field ("Always starts at: 200%").
            options = []
            for child in node["children"]:
                field = find_named(child, "Frame 265")
                option = {"text": texts(child)[0]["characters"], "y": self.place(child)["y"] - at["y"], "h": self.place(child)["h"]}
                if field:
                    option["field"] = {"text": texts(field)[0]["characters"], "x": self.place(field)["x"] - at["x"], "w": self.place(field)["w"]}
                options.append(option)
            selected = [i for i, c in enumerate(node["children"]) if rgb(fill(c)) == SELECTED]
            return {"type": "choices", "options": options, "selected": selected[0] if selected else -1, **at}
        if name == "Values" and kind == "INSTANCE":
            selected = [i for i, c in enumerate(node["children"]) if rgb(fill(c)) == SELECTED]
            return {"type": "segments", "options": words, "selected": selected[0] if selected else -1, **at}
        if name == "Values":
            swatches = [c["children"][0] for c in node["children"]]
            selected = [i for i, c in enumerate(node["children"]) if fill(c)]
            return {"type": "accents", "colors": [hex_color(fill(s)) for s in swatches], "selected": selected[0], **at}
        if name in ("Frame 265", "Frame 266"):
            return {"type": "field", "text": words[0] if words else "", **at}
        if name in ("Frame 268", "Frame 269"):
            return {"type": "file", "text": words[0] if len(words) > 1 else "", "button": words[-1], **at}
        if name == "Frame 141":
            return {"type": "button", "text": words[0], **at}
        if name == "wrapper":
            track = find_named(node, "range")
            thumb = find_named(track, "thumb")
            box, thumb_box = track["absoluteBoundingBox"], thumb["absoluteBoundingBox"]
            labels = [
                {"text": t["characters"], "x": self.place(t)["x"] - at["x"], "w": self.place(t)["w"], "align": t["style"]["textAlignHorizontal"]}
                for t in texts(node)
            ]
            return {
                "type": "slider",
                "value": round((thumb_box["x"] - box["x"]) / (box["width"] - thumb_box["width"]), 4),
                "trackY": self.place(track)["y"] - at["y"],
                "ticks": [
                    round(tick["absoluteBoundingBox"]["x"] - box["x"], 3)
                    for tick in find_named(track, "degrees")["children"]
                    if tick.get("opacity", 1) > 0
                ],
                "labelY": self.place(texts(node)[0])["y"] - at["y"] if labels else 0,
                "labels": labels,
                **at,
            }
        if name == "Frame 87":
            swatch = next(c for c in node["children"] if c["type"] == "RECTANGLE")
            return {"type": "color", "text": words[0], "color": hex_color(fill(swatch)), **at}
        return {"type": "custom", "name": name, "words": words, **at}


def sidebar(frame: dict, components: dict) -> tuple:
    panel = frame["children"][1]["children"][0]["children"][0]
    groups, selected = [], ""
    for node in panel["children"]:
        label = texts(node)[0]["characters"]
        if node["type"] == "FRAME":
            groups.append({"label": label, "categories": []})
            continue
        icon = icon_name(components[node["children"][0]["componentId"]])
        groups[-1]["categories"].append({"label": label, "icon": icon})
        if components[node["componentId"]]["name"] == "selected=yes":
            selected = label
    return groups, selected


def main() -> None:
    file = json.loads(FILE_JSON.read_text())
    components = file["components"]
    board = file["document"]["children"][0]["children"]
    frames, groups = {}, []
    for frame in board:
        if not frame["name"].startswith("Settings - "):
            continue
        groups, category = sidebar(frame, components)
        title = texts(frame["children"][0]["children"][1])[0]["characters"]
        page = Page(frame, components, category)
        # A frame may show its page scrolled; items are stored unscrolled (the first heading sits at y 10).
        scroll = 10 - min(item["y"] for item in page.items)
        for item in page.items:
            item["y"] = round(item["y"] + scroll, 3)
            if "labelY" in item:
                item["labelY"] = round(item["labelY"] + scroll, 3)
            if "control" in item:
                item["control"]["y"] = round(item["control"]["y"] + scroll, 3)
        frames[frame["id"]] = {"category": category, "title": title, "scroll": scroll, "items": page.items}
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        "// Generated by tools/figma-settings.py from the Figma export; do not edit.\n.pragma library\n\n"
        f"const groups = {json.dumps(groups, indent=1, ensure_ascii=False)}\n\n"
        f"const frames = {json.dumps(frames, indent=1, ensure_ascii=False)}\n"
    )
    custom = sorted({i["control"]["name"] for f in frames.values() for i in f["items"] if i["type"] == "row" and i["control"]["type"] == "custom"})
    rows = sum(1 for f in frames.values() for i in f["items"] if i["type"] == "row")
    for frame_id, frame in frames.items():
        keys = [i["key"] for i in frame["items"] if i["type"] == "row"]
        dupes = sorted({k for k in keys if keys.count(k) > 1})
        assert not dupes, f"duplicate row keys in {frame_id}: {dupes}"
    print(f"{len(frames)} frames, {rows} rows, custom controls: {custom} -> {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
