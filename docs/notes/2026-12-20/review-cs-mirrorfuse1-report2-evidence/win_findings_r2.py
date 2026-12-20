#!/usr/bin/env python3
"""Item 1 (round 3 second read): replay F1 (RadialHole on coaxial cylinder) and F2 (Centred Hole on Linear X 3-copy)
in hidden windows of trial (76b7c16f) and main (5caca27e), checking edit, Undo, Redo, and save + reopen.
Usage: python3 -I win_findings_r2.py <trial|main>
"""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewS" if BUILD == "trial" else "reviewSm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cs")
STOCKS = BASE / "r2/findings-stocks-main"
OUT = BASE / f"r2/win-findings-{BUILD}"
PROBE = ROOT / "target/release/cs-probe"
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = 90
EXT = ".solid.unchecked" if BUILD == "trial" else ".solid"

OUT.mkdir(parents=True, exist_ok=True)
(OUT / "data").mkdir(exist_ok=True)
(OUT / "locks").mkdir(exist_ok=True)
ENV = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS="1",
    MAKEPAD_WINDOW="1320x820@1",
    SOLID_DATA_DIR=str(OUT / "data"),
    SOLID_LOCK_DIR=str(OUT / "locks"),
)

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + HANG
    last = None
    while time.monotonic() < deadline:
        last = fn()
        if pred(last):
            return last
        time.sleep(0.08)
    raise AssertionError(f"waited {HANG}s for {desc}; last={str(last)[:400]}")

def rc(pid, *args):
    return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True)

def rco(pid, *args):
    r = rc(pid, *args)
    if r.returncode != 0:
        raise AssertionError(f"remote {args} failed rc={r.returncode} stderr={r.stderr}")
    return r.stdout

def get_status(pid):
    raw = rco(pid, "ui", "find", "path=status", "json=1")
    nodes = json.loads(raw)["trees"][0]["nodes"]
    return " | ".join(n.get("name", "") for n in nodes if n.get("name"))

def get_buttons(pid):
    raw = rco(pid, "ui", "find", "role=button", "json=1")
    return [n.get("name", "") for n in json.loads(raw)["trees"][0]["nodes"]]

def wait_at_rest(pid):
    deadline = time.monotonic() + HANG
    prev = None
    stable = 0
    while time.monotonic() < deadline:
        ui = rco(pid, "ui")
        busy = ("checking exact geometry" in ui) or ("Rebuilding" in ui)
        vols = re.findall(r'"([^"]*mm3[^"]*)"', ui)
        st = get_status(pid)
        sig = (st, tuple(vols))
        if not busy and sig == prev:
            stable += 1
            if stable >= 3:
                return st, vols, ui
        else:
            stable = 0
            prev = sig
        time.sleep(0.10)
    raise AssertionError(f"waited {HANG}s for at_rest; last={prev}")

def press(pid, name):
    out = rco(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    assert "handled:" in out, (name, out)

def click_view(pid, point, bounds, view):
    node = rco(pid, "ui", "find", "role=canvas")
    cx, cy, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
    lo, hi = bounds
    center = [(lo[i] + hi[i]) / 2 for i in range(3)]
    scale = math.tan(math.radians(16))
    half = min(math.atan(scale * width / height), math.radians(16))
    distance = 0.54 * math.dist(lo, hi) / math.sin(half)
    yaw, pitch = dict(Front=(0, 0), Right=(math.pi / 2, 0), Top=(0, math.pi / 2))[view]
    right = (math.cos(yaw), 0, -math.sin(yaw))
    up = (-math.sin(pitch) * math.sin(yaw), math.cos(pitch), -math.sin(pitch) * math.cos(yaw))
    rel = [point[i] - center[i] for i in range(3)]
    k = height / (2 * scale * distance)
    sx = round(cx + width / 2 + k * sum(right[i] * rel[i] for i in range(3)))
    sy = round(cy + height / 2 - k * sum(up[i] * rel[i] for i in range(3)))
    for ev in ("move", "click"):
        rco(pid, "mouse", f"k={ev}", f"x={sx}", f"y={sy}", "wait=1")

def find_node(pid, query):
    raw = rco(pid, "ui", "find", query, "json=1")
    nodes = json.loads(raw)["trees"][0]["nodes"]
    assert len(nodes) >= 1, (query, raw)
    return nodes[0]

def find_param_by_label(pid, label_text):
    for idx in range(8):
        r = rc(pid, "ui", "find", f"path=param{idx}_label", "json=1")
        if r.returncode != 0:
            continue
        for n in json.loads(r.stdout)["trees"][0]["nodes"]:
            if n.get("name") == label_text:
                return f"param{idx}"
    raise AssertionError(f"Could not find param label {label_text!r}")

def edit_field(pid, path, new_text):
    node = find_node(pid, f"path={path}")
    nid = node["id"]
    cur = node.get("value", "")
    out = rco(pid, "ui", "type", f"node={nid}", f"t={new_text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, (path, out)
    check = find_node(pid, f"path={path}")
    assert check.get("value") == new_text, f"{path} readback {check.get('value')!r} != {new_text!r}"
    rco(pid, "key", "c=ReturnKey", "wait=1")
    wait_at_rest(pid)

def run_window(label, doc_path, fn):
    log_path = OUT / f"{label}.app.log"
    with log_path.open("w") as sink:
        p = subprocess.Popen([str(APP), "--remote", str(doc_path)], env=ENV, stdout=sink, stderr=sink)
        try:
            def ready():
                if p.poll() is not None:
                    raise AssertionError(f"{label} exited early with {p.poll()}")
                return rc(p.pid, "ui")
            wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
            wait_at_rest(p.pid)
            return fn(p.pid)
        finally:
            if p.poll() is None:
                rc(p.pid, "quit")
                p.wait()
            assert p.poll() == 0

def measure(path, base_id, root_id):
    return subprocess.run([str(PROBE), "measure", str(path), str(base_id), str(root_id)], text=True, capture_output=True, check=True).stdout.strip()

def save_snap(pid, work, snap):
    press(pid, "Save")
    wait_for(lambda: get_status(pid), lambda s: "Saved" in s, "Saved")
    snap.write_bytes(work.read_bytes())

def select_hole(pid):
    btns = get_buttons(pid)
    hbtn = [b for b in btns if b == "Hole 1" or b.startswith("Hole 1 ")][0]
    rco(pid, "ui", "act", f'q=role=button name="{hbtn}"', "press", "wait=1")
    st, vols, _ = wait_at_rest(pid)
    return hbtn, st, vols

# F1: RadialHole on Linear Z cylinder (spacing 20 -> 10)
work1 = OUT / f"F1-radial-linz{EXT}"
work1.write_bytes((STOCKS / "F1-radial-linz.solid").read_bytes())
snaps1 = {k: OUT / f"F1-radial-{k}{EXT}" for k in ("made", "edit", "undo", "redo")}

def win_f1(pid):
    press(pid, "Right")
    press(pid, "Fit")
    click_view(pid, (5., 0., 25.), ((-5., -5., 0.), (5., 5., 30.)), "Right")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Selected: 1 face" in t, "Selected: 1 face")
    press(pid, "Hole")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Created Hole " in t, "Created Hole")
    wait_at_rest(pid)
    edit_field(pid, find_param_by_label(pid, "Diameter"), "2")
    save_snap(pid, work1, snaps1["made"])
    press(pid, "Linear Pattern 1")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Spacing" in t, "Spacing")
    edit_field(pid, find_param_by_label(pid, "Spacing"), "10")
    save_snap(pid, work1, snaps1["edit"])
    e_btn, e_st, e_vols = select_hole(pid)
    press(pid, "Undo")
    wait_at_rest(pid)
    save_snap(pid, work1, snaps1["undo"])
    u_btn, u_st, u_vols = select_hole(pid)
    press(pid, "Redo")
    wait_at_rest(pid)
    save_snap(pid, work1, snaps1["redo"])
    r_btn, r_st, r_vols = select_hole(pid)
    return dict(edit=(e_btn, e_st, e_vols), undo=(u_btn, u_st, u_vols), redo=(r_btn, r_st, r_vols))

res1 = run_window("F1-main", work1, win_f1)
re1 = run_window("F1-reopen", snaps1["redo"], lambda pid: select_hole(pid))
m1 = {k: measure(p, 3, 4) for k, p in snaps1.items()}
print(f"WIN_F1\t{BUILD}\tmade=[{m1['made']}]\tedit=[{m1['edit']}]\tundo=[{m1['undo']}]\tredo=[{m1['redo']}]\tui_edit={res1['edit']!r}\tui_undo={res1['undo']!r}\tui_redo={res1['redo']!r}\tui_reopen={re1!r}", flush=True)

# F2: Centred Hole on Linear X 3-copy (spacing 20 -> 10)
work2 = OUT / f"F2-centred-lin1d{EXT}"
work2.write_bytes((STOCKS / "F2-centred-lin1d.solid").read_bytes())
snaps2 = {k: OUT / f"F2-centred-{k}{EXT}" for k in ("made", "edit", "undo", "redo")}

def win_f2(pid):
    press(pid, "Front")
    press(pid, "Fit")
    click_view(pid, (20., -15., 20.), ((-50., -50., 0.), (50., 50., 20.)), "Front")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Selected: 1 face" in t, "Selected: 1 face")
    press(pid, "Hole")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Created Hole " in t, "Created Hole")
    wait_at_rest(pid)
    edit_field(pid, find_param_by_label(pid, "Diameter"), "2")
    edit_field(pid, find_param_by_label(pid, "Depth"), "2")
    press(pid, "Centre")
    wait_for(lambda: get_status(pid), lambda s: "centred" in s.lower(), "Hole centred")
    wait_at_rest(pid)
    save_snap(pid, work2, snaps2["made"])
    press(pid, "Linear Pattern 1")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Spacing" in t, "Spacing")
    edit_field(pid, find_param_by_label(pid, "Spacing"), "10")
    save_snap(pid, work2, snaps2["edit"])
    e_btn, e_st, e_vols = select_hole(pid)
    press(pid, "Undo")
    wait_at_rest(pid)
    save_snap(pid, work2, snaps2["undo"])
    u_btn, u_st, u_vols = select_hole(pid)
    press(pid, "Redo")
    wait_at_rest(pid)
    save_snap(pid, work2, snaps2["redo"])
    r_btn, r_st, r_vols = select_hole(pid)
    return dict(edit=(e_btn, e_st, e_vols), undo=(u_btn, u_st, u_vols), redo=(r_btn, r_st, r_vols))

res2 = run_window("F2-main", work2, win_f2)
re2 = run_window("F2-reopen", snaps2["redo"], lambda pid: select_hole(pid))
m2 = {k: measure(p, 6, 7) for k, p in snaps2.items()}
print(f"WIN_F2\t{BUILD}\tmade=[{m2['made']}]\tedit=[{m2['edit']}]\tundo=[{m2['undo']}]\tredo=[{m2['redo']}]\tui_edit={res2['edit']!r}\tui_undo={res2['undo']!r}\tui_redo={res2['redo']!r}\tui_reopen={re2!r}", flush=True)
