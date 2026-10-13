#!/usr/bin/env python3
"""Rename a font family so the bundled copy cannot be confused with a system font.

Qt resolves fonts by family name, and a system "Inter" (version 4) wins over the
bundled Inter 3.19 that the Figma renders use (D-014). The bundled files
therefore carry the family name "Vlc2 Inter".

Usage: tools/rename-font.py OLD NEW in.ttf out.ttf     (needs fontTools)
"""

import sys

from fontTools.ttLib import TTFont


def main() -> None:
    old, new, source, target = sys.argv[1:]
    font = TTFont(source)
    for record in font["name"].names:
        text = record.toUnicode()
        if record.nameID in (1, 4, 16, 18):
            record.string = text.replace(old, new)
        elif record.nameID in (3, 6):
            record.string = text.replace(old, new.replace(" ", ""))
    font.save(target)


if __name__ == "__main__":
    main()
