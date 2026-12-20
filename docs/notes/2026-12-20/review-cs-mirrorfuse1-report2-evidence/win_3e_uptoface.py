#!/usr/bin/env python3
"""Verify Item 3(e) Up to Face recovery in a hidden window on trial (76b7c16f)."""
import json, math, os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewS")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cs")
OUT = BASE / "r2/win-3cde-trial"
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = 90
ENV = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
           SOLID_DATA_DIR=str(OUT / "data"), SOLID_LOCK_DIR=str(OUT / "locks"))

def rc(pid, *args): return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True)
def rco(pid, *args):
    r = rc(pid, *args); assert r.returncode == 0, (args, r.stderr); return r.stdout
def get_status(pid):
    nodes = json.loads(rco(pid, "ui", "find", "path=status", "json=1"))["trees"][0]["nodes"]
    return " | ".join(n.get("name", "") for n in nodes if n.get("name"))
def get_buttons(pid):
    return [n.get("name", "") for n in json.loads(rco(pid, "ui", "find", "role=button", "json=1"))["trees"][0]["nodes"]]
def wait_at_rest(pid):
    deadline = time.monotonic() + HANG; prev = None; stable = 0
    while time.monotonic() < deadline:
        ui = rco(pid, "ui"); busy = ("checking exact geometry" in ui) or ("Rebuilding" in ui)
        vols = re.findall(r'"([^"]*mm3[^"]*)"', ui); st = get_status(pid); sig = (st, tuple(vols))
        if not busy and sig == prev:
            stable += 1
            if stable >= 3: return st, vols, ui
        else: stable = 0; prev = sig
        time.sleep(0.10)
    raise AssertionError("timeout")
def press(pid, name):
    out = rco(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1"); assert "handled:" in out, (name, out)
def click_front(pid, wx, wy, bounds):
    cx, cy, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', rco(pid, "ui", "find", "role=canvas")).groups())
    lo, hi = bounds; mid = [(lo[i]+hi[i])/2 for i in range(3)]
    diag = math.dist(lo, hi); fov = math.radians(32.0); scale = math.tan(fov/2)
    dist = 0.54 * diag / math.sin(min(math.atan(scale*(width/height)), fov/2))
    depth = dist - (hi[2] - mid[2])
    sx = round(cx + width/2 + (wx - mid[0]) / (depth * scale) * (height/2))
    sy = round(cy + height/2 - (wy - mid[1]) / (depth * scale) * (height/2))
    for ev in ("move", "click"): rco(pid, "mouse", f"k={ev}", f"x={sx}", f"y={sy}", "wait=1")

w = OUT / "3e-uptoface2.solid.unchecked"
w.write_bytes((BASE / "r2/3e-stocks-trial/3e-uptoface-mirror.solid.unchecked").read_bytes())
with (OUT / "3e-up2.app.log").open("w") as sink:
    p = subprocess.Popen([str(APP), "--remote", str(w)], env=ENV, stdout=sink, stderr=sink)
    try:
        while True:
            r = rc(p.pid, "ui")
            if r.returncode == 0 and "3D view" in r.stdout: break
            time.sleep(0.08)
        wait_at_rest(p.pid)
        u_btn = [b for b in get_buttons(p.pid) if b.startswith("Union 2")][0]
        press(p.pid, u_btn)
        st0, v0, ui0 = wait_at_rest(p.pid)
        # Click the joined top face while Union 2 is selected (or pick face then choose End = Up to Face)
        press(p.pid, "Front"); press(p.pid, "Fit")
        click_front(p.pid, -10.0, -15.0, ((-50., -50., 0.), (50., 50., 20.)))
        st_pick, _, _ = wait_at_rest(p.pid)
        # Re-select Union 2 if needed and click param0 / End = Up to Face
        u_btn2 = [b for b in get_buttons(p.pid) if b.startswith("Union 2")][0]
        press(p.pid, u_btn2)
        st_re, v_re, ui_re = wait_at_rest(p.pid)
        # Find End field node
        n_end = json.loads(rco(p.pid, "ui", "find", "path=param0", "json=1"))["trees"][0]["nodes"]
        print("BEFORE:", u_btn, st0, v0)
        print("PICKED:", st_pick)
        print("PARAM0:", n_end)
        # Pick the flat face first, then select Union 2 (which keeps the picked face or re-pick after typing Up to Face!)
        if n_end:
            nid = n_end[0]["id"]
            cur = n_end[0].get("value", "")
            rco(p.pid, "ui", "type", f"node={nid}", "t=Up to Face", "from=0", f"to={len(cur)}")
            rco(p.pid, "key", "c=ReturnKey", "wait=1")
            st_typed, v_typed, _ = wait_at_rest(p.pid)
            print("AFTER_RETURN:", st_typed, v_typed)
            # If it asks to click the flat face now, click it!
            click_front(p.pid, -10.0, -15.0, ((-50., -50., 0.), (50., 50., 20.)))
            st_clk2, v_clk2, _ = wait_at_rest(p.pid)
            print("AFTER_CLICK2:", st_clk2, v_clk2)
        u_btn3 = [b for b in get_buttons(p.pid) if b.startswith("Union 2")][0]
        press(p.pid, u_btn3)
        st_final, v_final, _ = wait_at_rest(p.pid)
        print("FINAL:", u_btn3, st_final, v_final)
    finally:
        if p.poll() is None:
            rc(p.pid, "quit"); p.wait()
        assert p.poll() == 0
