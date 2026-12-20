#!/usr/bin/env python3
"""Replay Item 1 in hidden windows of main and trial, reading full UI text via json=1."""
import json
import math
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co")
TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewL")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewLm")

PARTS = BASE / "parts"
LOGS = BASE / "window_logs"
DATA = BASE / "data"
LOCKS = BASE / "locks"
for d in (PARTS, LOGS, DATA, LOCKS):
    d.mkdir(parents=True, exist_ok=True)

HANG_SECONDS = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().strip())

def write_doc(path: Path, items, version=26):
    doc = {
        "format": "solid-document",
        "version": version,
        "units": "mm",
        "next_id": max(i["id"] for i in items) + 1,
        "items": items,
    }
    path.write_text(json.dumps(doc, indent=2))
    return path

def sq20_r30_items():
    # Sketch 1: quarter circle R=30 on XY from (0,0) to (30,30) centered at (0,30), ccw
    sk_path = {
        "id": 1, "name": "Sketch 1",
        "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0],
        "color": [138, 160, 186], "visible": True,
        "sketch": {
            "plane": "xy", "next_ids": [4, 2, 1],
            "points": [
                {"id": 1, "at": [0.0, 30.0]},
                {"id": 2, "at": [0.0, 0.0]},
                {"id": 3, "at": [30.0, 30.0]},
            ],
            "curves": [
                {"id": 1, "number": 1, "type": "arc", "center": 1, "start": 2, "end": 3, "clockwise": False},
            ],
            "constraints": [], "outlines": [],
        },
    }
    # Sketch 2: 20x20 square centered at (0,0) on YZ
    sk_prof = {
        "id": 2, "name": "Sketch 2",
        "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0],
        "color": [204, 176, 136], "visible": True,
        "sketch": {
            "plane": "yz", "next_ids": [5, 5, 2],
            "points": [
                {"id": 1, "at": [-10.0, -10.0]},
                {"id": 2, "at": [10.0, -10.0]},
                {"id": 3, "at": [10.0, 10.0]},
                {"id": 4, "at": [-10.0, 10.0]},
            ],
            "curves": [
                {"id": 1, "number": 1, "type": "line", "a": 1, "b": 2},
                {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3},
                {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4},
                {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1},
            ],
            "constraints": [],
            "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": True}],
        },
    }
    sw = {
        "id": 3, "name": "Sweep 1",
        "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0],
        "color": [150, 178, 146], "visible": True,
        "sweep": {"profile": 2, "path": 1},
    }
    return [sk_path, sk_prof, sw]

# Build documents
p_sq = write_doc(PARTS / "sq20_r30.solid.unchecked", sq20_r30_items())

# Top-wall through-hole diam 8 at 45 deg midpoint on z = +10
s2 = math.sqrt(0.5)
items_tophole = sq20_r30_items() + [{
    "id": 4, "name": "Hole 1",
    "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0],
    "color": [150, 178, 146], "visible": True,
    "hole": {
        "source": 3, "diameter": 8.0, "depth": None,
        "at": {"point": [30.0 * s2, 30.0 * (1.0 - s2), 10.0], "normal": [0.0, 0.0, 1.0]},
    },
    "suppressed": False,
}]
p_tophole = write_doc(PARTS / "sq20_r30_tophole.solid.unchecked", items_tophole)

# Curved outer-wall radial through-hole diam 8 at 45 deg, z = 0
items_wallhole = sq20_r30_items() + [{
    "id": 4, "name": "Hole 1",
    "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0],
    "color": [150, 178, 146], "visible": True,
    "hole": {
        "source": 3, "diameter": 8.0, "depth": None,
        "at": {"point": [40.0 * s2, 30.0 - 40.0 * s2, 0.0], "normal": [s2, -s2, 0.0]},
    },
    "suppressed": False,
}]
p_wallhole = write_doc(PARTS / "sq20_r30_wallhole.solid.unchecked", items_wallhole)

# Copy handle-and-funnel.solid and arc-sweep-hole.solid
p_handle = PARTS / "handle_and_funnel.solid"
shutil.copyfile(TRIAL_ROOT / "samples/handle-and-funnel.solid", p_handle)
p_arc_hole = PARTS / "arc_sweep_hole.solid"
shutil.copyfile(TRIAL_ROOT / "docs/notes/2026-12-05/review-w-work/parts/arc-sweep-hole.solid", p_arc_hole)

def collect_texts(tree):
    out = []
    for t in tree.get("trees", []):
        for n in t.get("nodes", []):
            role = n.get("role", "")
            for k in ("name", "text", "value"):
                v = n.get(k, "")
                if isinstance(v, str) and v:
                    out.append((role, k, v))
    return out

def run_window(root: Path, build_tag: str, doc_path: Path, target_name: str):
    app = root / "target/release/solid"
    remote = root / "target/release/solid-remote"
    log_path = LOGS / f"{build_tag}_{doc_path.stem}.log"
    data_dir = DATA / f"{build_tag}_{doc_path.stem}"
    lock_dir = LOCKS / f"{build_tag}_{doc_path.stem}"
    data_dir.mkdir(parents=True, exist_ok=True)
    lock_dir.mkdir(parents=True, exist_ok=True)

    env = dict(os.environ)
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = str(data_dir)
    env["SOLID_LOCK_DIR"] = str(lock_dir)
    env["SOLID_ENGINE_TRACE"] = "1"
    env.pop("SOLID_ENGINE", None)

    with log_path.open("w") as sink:
        proc = subprocess.Popen([str(app), "--remote", str(doc_path)], env=env, stdout=sink, stderr=sink)
        pid = None
        try:
            deadline = time.monotonic() + HANG_SECONDS
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"{build_tag} {doc_path.name} exited early: {log_path.read_text()[-1000:]}")
                txt = log_path.read_text()
                m = re.search(r"\[makepad-remote\] pid=(\d+)", txt)
                if m:
                    pid = m.group(1)
                    r = subprocess.run([str(remote), pid, "ui"], capture_output=True, text=True)
                    if r.returncode == 0 and f'button "{target_name}"' in r.stdout:
                        break
                time.sleep(0.1)
            else:
                raise RuntimeError(f"Timed out waiting for window {build_tag} {doc_path.name}")

            act = subprocess.run(
                [str(remote), pid, "ui", "act", f'q=role=button name="{target_name}"', "press", "wait=1"],
                capture_output=True, text=True,
            )
            if "handled:" not in act.stdout:
                raise RuntimeError(f"Failed to select {target_name}: {act.stdout} {act.stderr}")

            deadline = time.monotonic() + HANG_SECONDS
            measure_texts = []
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"{build_tag} {doc_path.name} exited during wait")
                r = subprocess.run([str(remote), pid, "ui", "json=1"], capture_output=True, text=True)
                if r.returncode == 0:
                    try:
                        tree = json.loads(r.stdout)
                    except json.JSONDecodeError:
                        time.sleep(0.1)
                        continue
                    texts = collect_texts(tree)
                    all_vals = [v for _, _, v in texts]
                    if any("mm3" in v for v in all_vals) and any("mm2, centre (" in v for v in all_vals) and not any("checking exact geometry" in v for v in all_vals):
                        seen = set()
                        for role, k, v in texts:
                            if role == "static_text" and k == "text" and any(tok in v for tok in ("mm3", "mm2", "centre (", "approximate")):
                                if v not in seen:
                                    seen.add(v)
                                    measure_texts.append(v)
                        break
                time.sleep(0.1)
            else:
                raise RuntimeError(f"Timed out waiting for mass properties on {build_tag} {doc_path.name}")
            return measure_texts, log_path.read_text()
        finally:
            if proc.poll() is None and pid is not None:
                subprocess.run([str(remote), pid, "quit"], capture_output=True, text=True)
                end = time.monotonic() + HANG_SECONDS
                while proc.poll() is None and time.monotonic() < end:
                    time.sleep(0.1)
            if proc.poll() is None:
                raise RuntimeError(f"Process {proc.pid} did not quit via remote quit!")

cases = [
    ("sq20_r30", p_sq, "Sweep 1"),
    ("sq20_r30_tophole", p_tophole, "Hole 1"),
    ("sq20_r30_wallhole", p_wallhole, "Hole 1"),
    ("arc_sweep_hole", p_arc_hole, "Feature 4"),
    ("handle_and_funnel", p_handle, "Sweep 1"),
]

results = {}
for label, path, target in cases:
    results[label] = {}
    for build_tag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT)]:
        texts, log_txt = run_window(root, build_tag, path, target)
        trace_lines = [ln for ln in log_txt.splitlines() if "[solid-engine]" in ln]
        results[label][build_tag] = {"texts": texts, "trace": trace_lines}
        print(f"=== {label} [{build_tag}] ===")
        for t in texts:
            print("  UI:", t)
        for tl in trace_lines[-3:]:
            print("  TRACE:", tl)

(BASE / "replay_windows_results.json").write_text(json.dumps(results, indent=2))
print("DONE replay_windows.py")
