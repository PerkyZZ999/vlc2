"""Walking the node tree of design/figma/file.json, shared by the generators in tools/ and tests/visual/."""

import re


def find(node: dict, node_id: str) -> dict | None:
    """The node with id `node_id` in `node`'s tree."""
    if node.get("id") == node_id:
        return node
    return next((found for child in node.get("children", []) if (found := find(child, node_id))), None)


def find_named(node: dict, name: str) -> dict | None:
    """The first node called `name` in `node`'s tree, depth first."""
    if node["name"] == name:
        return node
    return next((found for child in node.get("children", []) if (found := find_named(child, name))), None)


def texts(node: dict, visible_only: bool = False) -> list:
    """The TEXT nodes of `node`'s tree in order; with `visible_only`, not those under hidden children."""
    if node["type"] == "TEXT":
        return [node]
    return [text for child in node.get("children", []) if not visible_only or child.get("visible", True)
            for text in texts(child, visible_only)]


def solid(node: dict) -> dict | None:
    """The node's first visible solid fill (Figma lists paints bottom first)."""
    return next((p for p in node.get("fills", []) if p["type"] == "SOLID" and p.get("visible", True)), None)


def hex_color(paint: dict) -> str:
    return "#%02X%02X%02X" % tuple(round(paint["color"][k] * 255) for k in "rgb")


def fill_hex(node: dict) -> str:
    """`hex_color` of the node's `solid` fill, or "" without one."""
    paint = solid(node)
    return hex_color(paint) if paint else ""


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def rel_box(node: dict, origin: dict) -> dict:
    """The node's box relative to the point `origin`, to three decimals."""
    box = node["absoluteBoundingBox"]
    return {
        "x": round(box["x"] - origin["x"], 3),
        "y": round(box["y"] - origin["y"], 3),
        "w": round(box["width"], 3),
        "h": round(box["height"], 3),
    }
