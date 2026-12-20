#!/usr/bin/env python3
"""Drive hidden windows for all 7 body kinds x {Mirror, Pattern} on trial or main.
Usage: python3 -I win_kinds.py <trial|main>
"""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewN" if BUILD == "trial" else "reviewNm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn")
STOCKS = BASE / "kinds-stocks"
OUT = BASE / f"win-kinds-{BUILD}"
SAVED = BASE / f"saved-kinds-{BUILD}"
PROBE = BASE / f"probe-{BUILD}/target/release/cn-probe"
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = 90
EXT = ".solid.unchecked" if BUILD == "trial" else ".solid"

OUT.mkdir(parents=True, exist_ok=True)
SAVED.mkdir(parents=True, exist_ok=True)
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
    raise AssertionError(f"waited {HANG}s for {desc}; last={str(last)[:300]}")

def rc(pid, *args):
    return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True)

def rco(pid, *args):
    r = rc(pid, *args)
    if r.returncode != 0:
        raise AssertionError(f"remote {args} failed rc={r.returncode} stderr={r.stderr}")
    return r.stdout

def wait_settled(pid):
    wait_for(
        lambda: rco(pid, "ui"),
        lambda t: "checking exact geometry" not in t and "Rebuilding" not in t,
        "settled",
    )

def press(pid, name):
    out = rco(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    assert "handled:" in out, (name, out)

def click_front(pid, x, y, bounds):
    node = rco(pid, "ui", "find", "role=canvas")
    cx, cy, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
    lo, hi = bounds
    size = [hi[i] - lo[i] for i in range(3)]
    centre = [(hi[i] + lo[i]) / 2 for i in range(3)]
    spread = math.tan(math.radians(16))
    half = min(math.atan(spread * width / height), math.radians(16))
    scale = height * math.sin(half) / (1.08 * spread * math.hypot(*size))
    sx = round(cx + width / 2 + (x - centre[0]) * scale)
    sy = round(cy + height / 2 - (y - centre[1]) * scale)
    for k in ("move", "click"):
        rco(pid, "mouse", f"k={k}", f"x={sx}", f"y={sy}", "wait=1")

def get_param1_node(pid):
    raw = rco(pid, "ui", "find", "path=param1", "json=1")
    data = json.loads(raw)
    nodes = data["trees"][0]["nodes"]
    assert len(nodes) >= 1, raw
    return nodes[0]

def edit_param1(pid, new_text):
    node = get_param1_node(pid)
    nid = node["id"]
    cur = node.get("value", "")
    out = rco(pid, "ui", "type", f"node={nid}", f"t={new_text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, out
    # N-364: read whole text back with json=1 before Return!
    check = get_param1_node(pid)
    assert check.get("value") == new_text, f"readback mismatch: {check.get('value')!r} != {new_text!r}"
    rco(pid, "key", "c=ReturnKey", "wait=1")
    wait_for(lambda: get_param1_node(pid).get("value"), lambda v: v == new_text, f"param1 == {new_text}")
    wait_settled(pid)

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
            wait_settled(p.pid)
            return fn(p.pid)
        finally:
            if p.poll() is None:
                rc(p.pid, "quit")
                p.wait()
            assert p.poll() == 0, f"{label} non-zero exit {p.poll()}"

def measure(path, base_id, root_id):
    r = subprocess.run([str(PROBE), "measure", str(path), str(base_id), str(root_id)], text=True, capture_output=True, check=True)
    return r.stdout.strip()

KINDS = [
    ("ExtrudeUntil", ((-50., -50., 0.), (50., 50., 20.)), 9),
    ("OnFace",       ((-50., -50., 0.), (50., 50., 20.)), 9),
    ("OnPlane",      ((-50., -50., 0.), (50., 50., 20.)), 10),
    ("DeferredRepeat", ((-50., -50., 0.), (50., 50., 20.)), 6),
    ("SketchHoles",  ((-50., -50., 0.), (50., 50., 20.)), 8),
    ("RadialHole",   ((-50., -50., 0.), (50., 50., 26.)), 10),
    ("HoleToNext",   ((-50., -50., 0.), (50., 50., 30.)), 8),
]

win_count = 0
for kind, bounds, base_id in KINDS:
    for rep in ("Mirror", "Pattern"):
        work = OUT / f"{kind}-{rep}{EXT}"
        work.write_bytes((STOCKS / f"{kind}-{rep}.solid").read_bytes())

        # Step 1: Open stock, Front, Fit, click copy top at (20, -15), press Hole, Save
        def step_make(pid):
            press(pid, "Front")
            press(pid, "Fit")
            click_front(pid, 20., -15., bounds)
            wait_for(lambda: rco(pid, "ui"), lambda t: "Selected: 1 face" in t, "Selected: 1 face")
            press(pid, "Hole")
            wait_for(lambda: rco(pid, "ui"), lambda t: "Created Hole " in t, "Created Hole")
            wait_settled(pid)
            press(pid, "Save")
            wait_for(lambda: rco(pid, "ui"), lambda t: "Saved" in t, "Saved")
        run_window(f"{kind}-{rep}-1made", work, step_make)
        win_count += 1
        snap1 = SAVED / f"{kind}-{rep}-1made{EXT}"
        snap1.write_bytes(work.read_bytes())
        # Find the created Hole's id from JSON (last item id)
        doc_json = json.loads(snap1.read_text())
        hole_item = [it for it in doc_json["items"] if "hole" in it][-1]
        hole_id = hole_item["id"]
        hole_name = hole_item["name"]
        m1 = measure(snap1, base_id, hole_id)
        print(f"WIN_KIND\t{BUILD}\t{kind}\t{rep}\t1made\t{m1}", flush=True)

        if rep == "Mirror":
            # Step 2: Untick Keep Original, Save
            def step_untick(pid):
                press(pid, "Mirror 1")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Keep Original" in t, "Keep Original")
                r = rco(pid, "ui", "act", 'q=role=check_box name="Keep Original"', "toggle", "wait=1")
                assert "handled:" in r, r
                wait_settled(pid)
                press(pid, "Save")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Saved" in t, "Saved")
            run_window(f"{kind}-{rep}-2untick", work, step_untick)
            win_count += 1
            snap2 = SAVED / f"{kind}-{rep}-2untick{EXT}"
            snap2.write_bytes(work.read_bytes())
            m2 = measure(snap2, base_id, hole_id)
            print(f"WIN_KIND\t{BUILD}\t{kind}\t{rep}\t2untick\t{m2}", flush=True)

            # Step 3: Change Offset +1 (keep still unticked! tests BOTH unticked AND offset!), Save
            def step_offset(pid):
                press(pid, "Mirror 1")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Keep Original" in t, "Keep Original")
                cur = get_param1_node(pid)["value"]
                nxt = str(int(float(cur)) + 1)
                edit_param1(pid, nxt)
                press(pid, "Save")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Saved" in t, "Saved")
                return (cur, nxt)
            cur, nxt = run_window(f"{kind}-{rep}-3offset", work, step_offset)
            win_count += 1
            snap3 = SAVED / f"{kind}-{rep}-3offset{EXT}"
            snap3.write_bytes(work.read_bytes())
            m3 = measure(snap3, base_id, hole_id)
            print(f"WIN_KIND\t{BUILD}\t{kind}\t{rep}\t3offset({cur}->{nxt})\t{m3}", flush=True)

            # Step 4: Reopen saved file in a fresh window and check status & properties
            def step_reopen(pid):
                st = rco(pid, "ui", "find", "path=status", "json=1")
                r = rc(pid, "ui", "act", f'q=role=button name="{hole_name}"', "press", "wait=1")
                if r.returncode == 0 and "handled:" in r.stdout:
                    wait_settled(pid)
                ui = rco(pid, "ui")
                vols = re.findall(r'"([^"]*mm3[^"]*)"', ui)
                return (re.findall(r'"name"\s*:\s*"([^"]*)"', st), vols[:1])
            st_open, vols = run_window(f"{kind}-{rep}-4reopen", snap3, step_reopen)
            win_count += 1
            print(f"WIN_KIND_REOPEN\t{BUILD}\t{kind}\t{rep}\tstatus={st_open}\tvols={vols}", flush=True)
        else:
            # Pattern: Step 2: Change Spacing +1 (20 -> 21), Save
            def step_pitch(pid):
                press(pid, "Linear Pattern 1")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Spacing" in t, "Spacing")
                cur = get_param1_node(pid)["value"]
                v = int(float(cur))
                nxt = str(v + 1 if v >= 0 else v - 1)
                edit_param1(pid, nxt)
                press(pid, "Save")
                wait_for(lambda: rco(pid, "ui"), lambda t: "Saved" in t, "Saved")
                return (cur, nxt)
            cur, nxt = run_window(f"{kind}-{rep}-2pitch", work, step_pitch)
            win_count += 1
            snap2 = SAVED / f"{kind}-{rep}-2pitch{EXT}"
            snap2.write_bytes(work.read_bytes())
            m2 = measure(snap2, base_id, hole_id)
            print(f"WIN_KIND\t{BUILD}\t{kind}\t{rep}\t2pitch({cur}->{nxt})\t{m2}", flush=True)

            # Step 3: Reopen saved file in a fresh window and check status & properties
            def step_reopen(pid):
                st = rco(pid, "ui", "find", "path=status", "json=1")
                r = rc(pid, "ui", "act", f'q=role=button name="{hole_name}"', "press", "wait=1")
                if r.returncode == 0 and "handled:" in r.stdout:
                    wait_settled(pid)
                ui = rco(pid, "ui")
                vols = re.findall(r'"([^"]*mm3[^"]*)"', ui)
                return (re.findall(r'"name"\s*:\s*"([^"]*)"', st), vols[:1])
            st_open, vols = run_window(f"{kind}-{rep}-3reopen", snap2, step_reopen)
            win_count += 1
            print(f"WIN_KIND_REOPEN\t{BUILD}\t{kind}\t{rep}\tstatus={st_open}\tvols={vols}", flush=True)

print(f"WIN_KINDS_DONE\t{BUILD}\twindows={win_count}", flush=True)
