#!/usr/bin/env python3
"""GPU engine time of one process from DRM fdinfo (xe and i915 `drm-cycles-*`).

  gpu.py snapshot PID          prints one JSON line: {"rcs": [cycles, total], ...}
  gpu.py busy BEFORE AFTER     prints "render% video%" between two snapshots
                               (render = rcs + ccs, video = vcs + vecs; "-" when unknown)

Each DRM client is counted once even when several file descriptors share it.
"""
import json
import os
import sys


def snapshot(pid):
    clients = {}
    fdinfo = f"/proc/{pid}/fdinfo"
    for fd in os.listdir(fdinfo):
        try:
            with open(f"{fdinfo}/{fd}") as f:
                fields = dict(line.rstrip("\n").split(":", 1) for line in f if ":" in line)
        except OSError:
            continue
        client = fields.get("drm-client-id")
        if client is None:
            continue
        engines = {}
        for key, value in fields.items():
            if key.startswith("drm-cycles-"):
                name = key.removeprefix("drm-cycles-")
                total = fields.get(f"drm-total-cycles-{name}")
                if total is not None:
                    engines[name] = [int(value.split()[0]), int(total.split()[0])]
        clients[client.strip()] = engines
    merged = {}
    for engines in clients.values():
        for name, (cycles, total) in engines.items():
            entry = merged.setdefault(name, [0, total])
            entry[0] += cycles
            entry[1] = max(entry[1], total)
    return merged


def busy(before, after, names):
    used = elapsed = 0
    for name in names:
        if name in before and name in after:
            used += after[name][0] - before[name][0]
            elapsed = max(elapsed, after[name][1] - before[name][1])
    return f"{100 * used / elapsed:.1f}" if elapsed > 0 else "-"


if __name__ == "__main__":
    if sys.argv[1] == "snapshot":
        try:
            print(json.dumps(snapshot(sys.argv[2])))
        except OSError:
            print("{}")
    else:
        before, after = json.loads(sys.argv[2]), json.loads(sys.argv[3])
        print(busy(before, after, ["rcs", "ccs"]), busy(before, after, ["vcs", "vecs"]))
