#!/usr/bin/env python3
"""Review DR Read 2 — Item 9 hidden window on trial (97f54a3d):
Open Finding 1's saved document, verify its words in the tree and status line,
perform Replace Reference as the words say, verify recovery, Save, and quit cleanly."""
import json, os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr")
WIN = BASE / "r2/win"
WIN.mkdir(parents=True, exist_ok=True)
(WIN / "data").mkdir(exist_ok=True)
(WIN / "locks").mkdir(exist_ok=True)

APP, REMOTE = ROOT / "target/release/solid", ROOT / "target/release/solid-remote"
HANG = int((ROOT / "tools/gate/hang-seconds").read_text().strip() or "90")
ENV = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
           SOLID_DATA_DIR=str(WIN / "data"), SOLID_LOCK_DIR=str(WIN / "locks"))

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + HANG
    last = None
    while time.monotonic() < deadline:
        last = fn()
        if pred(last):
            return last
        time.sleep(0.1)
    raise AssertionError(f"waited {HANG}s for {desc}; last={str(last)[-600:]}")

def rc(pid, *args):
    return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True, timeout=HANG)

def rco(pid, *args):
    r = rc(pid, *args)
    assert r.returncode == 0, f"remote {args} rc={r.returncode} {r.stderr}"
    return r.stdout

def nodes(pid, q):
    r = rc(pid, "ui", "find", q, "json=1")
    return json.loads(r.stdout)["trees"][0]["nodes"] if r.returncode == 0 else []

def status(pid):
    return " | ".join(n.get("name", "") for n in nodes(pid, "path=status") if n.get("name"))

def buttons(pid):
    return [n.get("name", "") for n in nodes(pid, "role=button")]

def at_rest(pid):
    deadline = time.monotonic() + HANG
    prev, stable = None, 0
    while time.monotonic() < deadline:
        ui = rco(pid, "ui")
        busy = "checking exact geometry" in ui or "Rebuilding" in ui
        sig = (status(pid), tuple(re.findall(r"volume [0-9.]+ mm3", ui)))
        if not busy and sig == prev:
            stable += 1
            if stable >= 3:
                return ui
        else:
            stable, prev = 0, sig
        time.sleep(0.1)
    raise AssertionError(f"waited {HANG}s for rest; last={prev}")

def press(pid, name):
    out = rco(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    assert "handled:" in out, (name, out)

src = BASE / "r2/files/finding1-trial.solid.unchecked"
doc = WIN / "finding1-win.solid.unchecked"
doc.write_bytes(src.read_bytes())

log = WIN / "finding1.app.log"
with log.open("w") as sink:
    p = subprocess.Popen([str(APP), "--remote", str(doc)], env=ENV, stdout=sink, stderr=sink)
    try:
        def ready():
            if p.poll() is not None:
                raise AssertionError(f"exited early {p.poll()}")
            return rc(p.pid, "ui")
        wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
        ui0 = at_rest(p.pid)
        # Find Hole 1 row button in the tree
        hole_btns = [b for b in buttons(p.pid) if b == "Hole 1" or b.startswith("Hole 1 ")]
        print("BEFORE_HOLE_BTNS:", hole_btns, flush=True)
        print("BEFORE_STATUS_INITIAL:", status(p.pid), flush=True)
        assert hole_btns, buttons(p.pid)
        press(p.pid, hole_btns[0])
        ui_sel = at_rest(p.pid)
        print("BEFORE_STATUS_SELECTED:", status(p.pid), flush=True)
        # Collect static_text lines mentioning Hole 1 / gone / replacement / Replace
        texts = [n.get("name", "") for n in nodes(p.pid, "role=static_text") if n.get("name")]
        rel_texts = [t for t in texts if any(w in t for w in ("Hole 1", "gone", "replacement", "Replace", "volume"))]
        print("BEFORE_TEXTS:", json.dumps(rel_texts), flush=True)
        all_btns = buttons(p.pid)
        print("BEFORE_REPLACE_BTN:", [b for b in all_btns if "Replace" in b], flush=True)
        rco(p.pid, "grab", f"out={WIN / 'finding1-before.png'}")

        # Now do Use Pick (Replace Reference) as the words say: "Press Use Pick, then click the new flat face"
        rep_btns = [b for b in all_btns if b in ("Use Pick", "Replace Reference")]
        assert rep_btns, f"no Use Pick / Replace Reference button in {all_btns}"
        # Orient to Top view first so the flat top cap is face-on!
        if "Top" in all_btns:
            press(p.pid, "Top")
            at_rest(p.pid)
        press(p.pid, rep_btns[0])
        at_rest(p.pid)
        print("REPLACE_MODE_STATUS:", status(p.pid), flush=True)

        # Find 3D view canvas rect
        node = rco(p.pid, "ui", "find", "role=canvas")
        vx, vy, vw, vh = map(int, re.search(r"(\d+),(\d+) (\d+)x(\d+)", node).groups())
        cx, cy = vx + vw // 2, vy + vh // 2
        print(f"VIEW_RECT: x={vx} y={vy} w={vw} h={vh} center=({cx},{cy})", flush=True)

        # Click candidate points near center (bounded 9-point probe) until Hole 1 recovers!
        offsets = [(0, 0), (-60, 0), (60, 0), (0, -60), (0, 60), (-40, -40), (40, -40), (-40, 40), (40, 40)]
        replaced = False
        for dx, dy in offsets:
            x, y = cx + dx, cy + dy
            for kind in ("move", "click"):
                rco(p.pid, "mouse", f"k={kind}", f"x={x}", f"y={y}", "wait=1")
            ui_now = at_rest(p.pid)
            hb = [b for b in buttons(p.pid) if b == "Hole 1" or b.startswith("Hole 1 ")]
            st = status(p.pid)
            print(f"CLICK ({x},{y}) -> hole_btn={hb} status={st}", flush=True)
            if hb and hb[0] == "Hole 1" and "failed" not in hb[0] and "gone" not in st:
                replaced = True
                break
        assert replaced, "Use Pick / Replace Reference did not land on a valid face"

        # Read Properties / volume after Replace Reference
        ui_after = at_rest(p.pid)
        vols = re.findall(r"volume ([0-9.]+) mm3", ui_after)
        if not vols and "Properties" in buttons(p.pid):
            press(p.pid, "Properties")
            ui_after = at_rest(p.pid)
            vols = re.findall(r"volume ([0-9.]+) mm3", ui_after)
        hb_after = [b for b in buttons(p.pid) if b == "Hole 1" or b.startswith("Hole 1 ")]
        print("AFTER_HOLE_BTNS:", hb_after, flush=True)
        print("AFTER_STATUS:", status(p.pid), flush=True)
        print("AFTER_VOLUMES:", vols, flush=True)
        rco(p.pid, "grab", f"out={WIN / 'finding1-after.png'}")

        press(p.pid, "Save")
        wait_for(lambda: status(p.pid), lambda s: "Saved" in s, "Saved")
        print("SAVED_STATUS:", status(p.pid), flush=True)
    finally:
        if p.poll() is None:
            rc(p.pid, "quit")
            p.wait(timeout=HANG)
        print(f"WINDOW finding1-trial pid={p.pid} ended_by=quit exit={p.returncode}", flush=True)
