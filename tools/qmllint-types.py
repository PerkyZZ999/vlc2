#!/usr/bin/env python3
"""Writes lint-only QML type descriptions for the Rust bridges and the video item.

qtbridge registers PlayerBridge, LibraryBridge, SettingsBridge and AppContext (module
`vlc2_app`) at run time and vlc2-video registers `Vlc2.Video`, so qmllint cannot see
them. This reads the `#[qobject]` impls (qproperty!, #[qsignal], #[qslot]) and
mpvvideoitem.h and writes qmldir + .qmltypes under OUT (default target/qmllint-types),
which tools/qmllint.sh passes with -I. Nothing here is used by the app itself.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "crates/vlc2-app/src"
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/qmllint-types"
TYPES = {"f64": "double", "f32": "double", "bool": "bool", "String": "QString", "&str": "QString",
         "i32": "int", "i64": "qlonglong", "u32": "uint", "u64": "qulonglong", "usize": "qulonglong", "Vec<String>": "QStringList", "i16": "int", "u8": "int", "u16": "int", "f64 ": "double"}


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def qt_type(rust):
    rust = rust.strip()
    if rust not in TYPES:
        raise SystemExit(f"qmllint-types: no QML type for Rust type {rust!r}; add it to TYPES")
    return TYPES[rust]


def bridge(path):
    text = path.read_text()
    impl = re.search(r"#\[qobject\(([^)]*)\)\]\s*impl (\w+) \{", text)
    if not impl:
        return None
    flags, name = impl.group(1), impl.group(2)
    struct = re.search(r"pub struct %s \{(.*?)\n\}" % name, text, re.S)
    fields = dict(re.findall(r"^\s*(?:pub )?(\w+): ([^,\n]+),", struct.group(1), re.M)) if struct else {}
    props = [(p, fields[m], n) for p, m, n in re.findall(r'qproperty!\("(\w+)", Member = (\w+), Notify = (\w+)\)', text)]
    signals = [(n, a) for n, a in re.findall(r"#\[qsignal\]\s*(?:pub )?fn (\w+)\(&mut self(.*?)\);", text, re.S)]
    slots = re.findall(r"#\[qslot\]\s*(?:pub )?fn (\w+)\(&(?:mut )?self(.*?)\)(?:\s*->\s*([^{]+?))?\s*\{", text, re.S)
    return name, "Singleton" in flags, props, signals, slots


def params(args):
    out = []
    for arg in filter(None, (a.strip() for a in args.split(","))):
        n, t = arg.split(":", 1)
        out.append(f'            Parameter {{ name: "{camel(n.strip())}"; type: "{qt_type(t)}" }}')
    return out


def component(name, singleton, props, signals, slots):
    lines = ["    Component {", f'        name: "{name}"', '        prototype: "QObject"',
             f'        exports: ["vlc2_app/{name} 1.0"]', "        exportMetaObjectRevisions: [256]"]
    if singleton:
        lines += ["        isCreatable: false", "        isSingleton: true"]
    for prop, rust, notify in props:
        lines.append(f'        Property {{ name: "{prop}"; type: "{qt_type(rust)}"; read: "{prop}"; notify: "{camel(notify)}" }}')
    for sig, args in signals:
        lines += ["        Signal {", f'            name: "{camel(sig)}"', *params(args), "        }"]
    for slot, args, ret in slots:
        lines += ["        Method {", f'            name: "{camel(slot)}"']
        if ret and ret.strip() != "()":
            lines.append(f'            type: "{qt_type(ret)}"')
        lines += [*params(args), "        }"]
    return lines + ["    }"]


def main():
    found = [b for b in (bridge(p) for p in sorted(SRC.glob("*.rs"))) if b]
    module = OUT / "vlc2_app"
    module.mkdir(parents=True, exist_ok=True)
    body = ["import QtQuick.tooling 1.2", "", "Module {"]
    for b in found:
        body += component(*b)
    (module / "vlc2_app.qmltypes").write_text("\n".join(body + ["}", ""]))
    (module / "qmldir").write_text("module vlc2_app\ntypeinfo vlc2_app.qmltypes\n")

    header = (ROOT / "crates/vlc2-video/cpp/mpvvideoitem.h").read_text()
    video = OUT / "Vlc2/Video"
    video.mkdir(parents=True, exist_ok=True)
    sigs = re.findall(r"void (\w+)\(\);", header.split("signals:")[1].split("private:")[0])
    item = ["import QtQuick.tooling 1.2", "", "Module {", "    Component {", '        name: "MpvVideoItem"',
            '        prototype: "QQuickItem"' if "QQuickRhiItem" in header else '        prototype: "QQuickItem"',
            '        exports: ["Vlc2.Video/MpvVideoItem 1.0"]', "        exportMetaObjectRevisions: [256]",
            '        Property { name: "mpvHandle"; type: "qlonglong"; read: "mpvHandle"; write: "setMpvHandle"; notify: "mpvHandleChanged" }']
    item += [f'        Signal {{ name: "{s}" }}' for s in sigs]
    (video / "video.qmltypes").write_text("\n".join(item + ["    }", "}", ""]))
    (video / "qmldir").write_text("module Vlc2.Video\ntypeinfo video.qmltypes\ndepends QtQuick\n")
    print(f"qmllint-types: {len(found)} bridges, MpvVideoItem -> {OUT}")


main()
