#!/usr/bin/env python3
"""Generate the QML icon data from the Figma export.

Reads design/figma/file.json (needs vector paths: tools/figma-export.py) and
writes crates/vlc2-app/qml/Vlc2/Ui/icons/IconData.js: every variant of the
Figma "Icon" component set as outline paths in a 24x24 box. Strokes are already
outlined by Figma, so every path is a fill.

Figma's stroke outlines are many abutting pieces, and an inside/outside stroke
is the centred outline still to be clipped by the shape. Both are resolved here
with QPainterPath booleans, one clean outline per colour, because Qt Quick
Shapes cannot clip and mis-renders abutting sub-paths.

Text inside icons (the "15" of the skip buttons) has no outline in the export,
so it is set here from the bundled font, on Figma's whole-pixel baseline.

Each icon has a main colour (its most used one, overridable from QML); other
colours are stored as Theme token names. Needs PySide6 and fontTools.
"""

import json
import re
import sys
from pathlib import Path

from fontTools.pens.basePen import BasePen
from fontTools.ttLib import TTFont
from PySide6.QtCore import QPointF, Qt
from PySide6.QtGui import QPainterPath

ROOT = Path(__file__).resolve().parent.parent
FILE_JSON = ROOT / "design" / "figma" / "file.json"
THEME = ROOT / "crates" / "vlc2-app" / "qml" / "Vlc2" / "Ui" / "Theme.qml"
OUT = ROOT / "crates" / "vlc2-app" / "qml" / "Vlc2" / "Ui" / "icons" / "IconData.js"
FONTS = ROOT / "crates" / "vlc2-app" / "fonts"
FONT_WEIGHTS = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}
ICON_SET = "42:356"
IDENTITY = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
ARITY = {"M": 2, "L": 2, "C": 6, "Q": 4, "H": 1, "V": 1, "Z": 0}


def find(node: dict, node_id: str) -> dict | None:
    if node.get("id") == node_id:
        return node
    for child in node.get("children", []):
        if found := find(child, node_id):
            return found
    return None


def compose(a, b):
    """Affine a∘b for 2x3 matrices (apply b, then a)."""
    return tuple(
        (a[r][0] * b[0][0] + a[r][1] * b[1][0], a[r][0] * b[0][1] + a[r][1] * b[1][1],
         a[r][0] * b[0][2] + a[r][1] * b[1][2] + a[r][2])
        for r in (0, 1)
    )


def to_painter_path(path: str, m) -> QPainterPath:
    """Parses an absolute SVG path (M L C Q H V Z) and applies an affine matrix."""
    tokens = re.findall(r"[A-Za-z]|-?\d*\.?\d+(?:e-?\d+)?", path)
    out, i, cur = QPainterPath(), 0, (0.0, 0.0)
    point = lambda x, y: QPointF(m[0][0] * x + m[0][1] * y + m[0][2], m[1][0] * x + m[1][1] * y + m[1][2])
    while i < len(tokens):
        cmd = tokens[i]
        if cmd not in ARITY:
            sys.exit(f"unsupported path command {cmd!r} in {path[:60]}")
        i += 1
        if cmd == "Z":
            out.closeSubpath()
            continue
        while True:
            args = [float(t) for t in tokens[i:i + ARITY[cmd]]]
            i += ARITY[cmd]
            if cmd == "H":
                args = [args[0], cur[1]]
            elif cmd == "V":
                args = [cur[0], args[0]]
            pts = [point(x, y) for x, y in zip(args[0::2], args[1::2])]
            cur = (args[-2], args[-1])
            {"M": out.moveTo, "C": out.cubicTo, "Q": out.quadTo}.get(cmd, out.lineTo)(*pts)
            if i >= len(tokens) or tokens[i] in ARITY:
                break
    return out


def number(value: float) -> str:
    text = f"{value:.3f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def to_svg(path: QPainterPath) -> str:
    out, start, i = [], None, 0
    xy = lambda e: f"{number(e.x)} {number(e.y)}"
    close = lambda: out.append("Z") if start is not None else None
    while i < path.elementCount():
        e = path.elementAt(i)
        if e.isMoveTo():
            close()
            start = e
            out.append("M" + xy(e))
        elif e.isLineTo():
            out.append("L" + xy(e))
        else:
            out.append("C" + " ".join(xy(path.elementAt(i + k)) for k in range(3)))
            i += 2
        i += 1
    close()
    return "".join(out)


def geometry(node: dict, name: str, matrix) -> QPainterPath:
    """Union of a node's fill or stroke outlines, in icon coordinates."""
    out = QPainterPath()
    out.setFillRule(Qt.FillRule.WindingFill)
    for shape in node.get(name, []):
        path = to_painter_path(shape["path"], matrix)
        path.setFillRule(Qt.FillRule.OddEvenFill if shape.get("windingRule") == "EVENODD" else Qt.FillRule.WindingFill)
        out = out.united(path.simplified())
    return out


class PathPen(BasePen):
    """Draws glyphs into a QPainterPath: scaled, y flipped, moved to an origin."""

    def __init__(self, glyphs, path: QPainterPath, scale: float, matrix):
        super().__init__(glyphs)
        self.path, self.scale, self.matrix, self.origin = path, scale, matrix, (0.0, 0.0)

    def point(self, pt) -> QPointF:
        x, y = self.origin[0] + pt[0] * self.scale, self.origin[1] - pt[1] * self.scale
        m = self.matrix
        return QPointF(m[0][0] * x + m[0][1] * y + m[0][2], m[1][0] * x + m[1][1] * y + m[1][2])

    def _moveTo(self, pt):
        self.path.moveTo(self.point(pt))

    def _lineTo(self, pt):
        self.path.lineTo(self.point(pt))

    def _curveToOne(self, a, b, c):
        self.path.cubicTo(self.point(a), self.point(b), self.point(c))

    def _qCurveToOne(self, a, b):
        self.path.quadTo(self.point(a), self.point(b))

    def _closePath(self):
        self.path.closeSubpath()


def text_geometry(node: dict, matrix) -> QPainterPath:
    """Outline of a single-line, left-aligned TEXT node set in the bundled font."""
    style = node["style"]
    font = TTFont(FONTS / f"Inter-{FONT_WEIGHTS[style['fontWeight']]}.ttf")
    scale = style["fontSize"] / font["head"].unitsPerEm
    ascent, height = font["hhea"].ascent * scale, (font["hhea"].ascent - font["hhea"].descent) * scale
    # Figma: line box = rounded font height, baseline on a whole pixel (see UiText.qml).
    baseline = round(ascent + (round(height) - height) / 2)
    glyphs, cmap, advances = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
    path = QPainterPath()
    path.setFillRule(Qt.FillRule.WindingFill)
    pen, x = PathPen(glyphs, path, scale, matrix), 0.0
    for char in node["characters"]:
        name = cmap[ord(char)]
        pen.origin = (x, baseline)
        glyphs[name].draw(pen)
        x += advances[name][0] * scale
    return path.simplified()


def solid(paints: list) -> str | None:
    """Hex colour of the top visible solid paint, if any."""
    for paint in reversed(paints or []):
        if paint.get("visible", True) and paint["type"] == "SOLID":
            c = paint["color"]
            return "#%02X%02X%02X" % tuple(round(c[k] * 255) for k in "rgb")
    return None


def collect(node: dict, matrix, out: dict) -> None:
    """Adds the node tree's outlines to `out` (colour -> QPainterPath, paint order kept)."""
    if node.get("visible") is False:
        return
    fill = text_geometry(node, matrix) if node["type"] == "TEXT" else geometry(node, "fillGeometry", matrix)
    stroke = geometry(node, "strokeGeometry", matrix)
    # Open paths have no inside: Figma strokes them centred and exports no fill outline.
    if node.get("strokeAlign") == "INSIDE" and not fill.isEmpty():
        stroke = stroke.intersected(fill)
    elif node.get("strokeAlign") == "OUTSIDE":
        stroke = stroke.subtracted(fill)
    for path, paints in ((fill, "fills"), (stroke, "strokes")):
        colour = solid(node.get(paints))
        if colour and not path.isEmpty():
            for other in out:
                if other != colour:
                    out[other] = out[other].subtracted(path)
            out[colour] = out.get(colour, QPainterPath()).united(path)
    # A boolean operation carries the finished outline; its operands must not be drawn again.
    if node["type"] == "BOOLEAN_OPERATION":
        return
    for child in node.get("children", []):
        collect(child, compose(matrix, child["relativeTransform"]), out)


def key(name: str) -> str:
    """`name=folder, state=active, two-tone=yes` -> `folder-active-twotone`."""
    props = dict(part.split("=", 1) for part in name.split(", "))
    parts = [props.pop("name")]
    twotone = props.pop("two-tone", "no") == "yes"
    parts += [v for v in props.values() if v != "default"]
    if twotone:
        parts.append("twotone")
    return re.sub(r"[^a-z0-9]+", "-", "-".join(parts).lower()).strip("-")


def theme_tokens() -> dict:
    """Dark-theme hex -> token name, first definition wins."""
    tokens: dict = {}
    for name, value in re.findall(r'readonly property color (\w+): (?:accent > 0 \? [^:]+ : )?(?:dark \? )?"(#[0-9A-Fa-f]{6})"', THEME.read_text()):
        tokens.setdefault(value.upper(), name)
    return tokens


def main() -> None:
    icon_set = find(json.loads(FILE_JSON.read_text())["document"], ICON_SET)
    tokens = theme_tokens()
    icons: dict = {}
    for component in icon_set["children"]:
        layers: dict = {}
        collect(component, IDENTITY, layers)
        shapes = [(colour, to_svg(path)) for colour, path in layers.items() if not path.isEmpty()]
        if not shapes:
            continue
        main_colour = max(shapes, key=lambda shape: len(shape[1]))[0]
        name = base = key(component["name"])
        suffix = 2
        while name in icons:
            name, suffix = f"{base}-{suffix}", suffix + 1
        missing = {c for c, _ in shapes if c not in tokens}
        if missing:
            print(f"{name}: colours without a Theme token: {', '.join(sorted(missing))}", file=sys.stderr)
        icons[name] = {
            "c": tokens.get(main_colour, main_colour),
            "p": [
                {"d": d, **({"c": tokens.get(colour, colour)} if colour != main_colour else {})}
                for colour, d in shapes
            ],
        }
    body = ",\n".join(f"    {json.dumps(name)}: {json.dumps(icon, separators=(',', ':'))}" for name, icon in sorted(icons.items()))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        ".pragma library\n"
        "// Generated by tools/figma-icons.py from the Figma \"Icon\" component set. Do not edit.\n"
        "// name -> { c: main colour (Theme token), p: [{ d: path (even-odd fill), c?: other Theme token }] }\n"
        f"const icons = {{\n{body}\n}}\n"
    )
    print(f"{len(icons)} icons -> {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KiB)")


if __name__ == "__main__":
    main()
