#!/usr/bin/env python3
"""Review DR Item 1 hidden windows.
Usage: python3 -I win_item1.py <trial-click | trial-open-main | main-open-main>
Hidden windows only, private data/lock dirs, ended only by solid-remote quit."""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr")
WIN = BASE / "win"
WIN.mkdir(parents=True, exist_ok=True)
(WIN / "data").mkdir(exist_ok=True)
(WIN / "locks").mkdir(exist_ok=True)

TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm")
HANG = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().strip() or "90")

def make_env():
    return dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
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

def rc(remote, pid, *args):
    return subprocess.run([str(remote), str(pid), *args], text=True, capture_output=True, timeout=HANG)

def rco(remote, pid, *args):
    r = rc(remote, pid, *args)
    assert r.returncode == 0, f"remote {args} rc={r.returncode} {r.stderr}"
    return r.stdout

def nodes(remote, pid, q):
    r = rc(remote, pid, "ui", "find", q, "json=1")
    return json.loads(r.stdout)["trees"][0]["nodes"] if r.returncode == 0 else []

def status(remote, pid):
    return " | ".join(n.get("name", "") for n in nodes(remote, pid, "path=status") if n.get("name"))

def at_rest(remote, pid):
    deadline = time.monotonic() + HANG
    prev, stable = None, 0
    while time.monotonic() < deadline:
        ui = rco(remote, pid, "ui")
        busy = "checking exact geometry" in ui or "Rebuilding" in ui
        sig = (status(remote, pid), tuple(re.findall(r'volume [0-9.]+ mm3', ui)))
        if not busy and sig == prev:
            stable += 1
            if stable >= 3:
                return ui
        else:
            stable, prev = 0, sig
        time.sleep(0.1)
    raise AssertionError(f"waited {HANG}s for rest; last={prev}")

def press(remote, pid, name):
    out = rco(remote, pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    assert "handled:" in out, (name, out)

def click(remote, pid, x, y):
    for kind in ("move", "click"):
        rco(remote, pid, "mouse", f"k={kind}", f"x={x}", f"y={y}", "wait=1")

def canvas(remote, pid):
    node = rco(remote, pid, "ui", "find", "role=canvas")
    return tuple(map(int, re.search(r"(\d+),(\d+) (\d+)x(\d+)", node).groups()))

def field_after(remote, pid, label):
    # Read full values via json=1 (decision N-364)
    all_nodes = nodes(remote, pid, "role=text_field")
    lines = rco(remote, pid, "ui").splitlines()
    for k, l in enumerate(lines):
        if re.search(rf'static_text "{re.escape(label)}" ', l):
            for m in lines[k + 1:k + 3]:
                v = re.search(r'#([a-f0-9]+) text_field', m)
                if v:
                    nid = v.group(1)
                    full = next((n.get("value", "") for n in all_nodes if n.get("id") == nid), "")
                    return nid, full
    raise AssertionError(f"no field after {label}")

def set_field(remote, pid, label, text):
    nid, cur = field_after(remote, pid, label)
    out = rco(remote, pid, "ui", "type", f"node={nid}", f"t={text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, out
    _, back = field_after(remote, pid, label)
    assert back == text, f"readback {back!r} != {text!r}"
    rco(remote, pid, "key", "c=ReturnKey", "wait=1")
    wait_for(lambda: field_after(remote, pid, label)[1], lambda v: v == text, f"{label}={text}")
    at_rest(remote, pid)

def volume(ui):
    v = re.findall(r"volume ([0-9.]+) mm3", ui)
    return v[-1] if v else None

def rows(ui):
    return [m for m in re.findall(r'button "([^"]+)"', ui) if re.match(r"(Hole|Circular|Extrude|Sketch)", m)]

def run_window(root, label, doc, fn):
    app, remote = root / "target/release/solid", root / "target/release/solid-remote"
    log = WIN / f"{label}.app.log"
    with log.open("w") as sink:
        p = subprocess.Popen([str(app), "--remote", str(doc)], env=make_env(), stdout=sink, stderr=sink)
        try:
            def ready():
                if p.poll() is not None:
                    raise AssertionError(f"{label} exited early {p.poll()}")
                return rc(remote, p.pid, "ui")
            wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
            at_rest(remote, p.pid)
            return fn(remote, p.pid)
        finally:
            if p.poll() is None:
                rc(remote, p.pid, "quit")
                p.wait(timeout=HANG)
            print(f"WINDOW {label} pid={p.pid} ended_by=quit exit={p.returncode}", flush=True)

def do_click_six(remote, pid):
    press(remote, pid, "Top")
    press(remote, pid, "Fit")
    at_rest(remote, pid)
    x, y, width, height = canvas(remote, pid)
    click(remote, pid, x + 8, y + 8)
    press(remote, pid, "Hole")
    wait_for(lambda: rco(remote, pid, "ui"), lambda u: "Click a flat or cylindrical face" in u, "Hole prompt")
    spread = math.tan(math.radians(16))
    half = min(math.atan(spread * width / height), math.radians(16))
    scale = height * math.sin(half) / (1.08 * spread * math.hypot(34., 10., 30.78))
    click(remote, pid, round(x + width / 2 + 16 * scale), round(y + height / 2))
    wait_for(lambda: rco(remote, pid, "ui"), lambda u: "Created Hole 1" in u, "Created Hole 1")
    at_rest(remote, pid)
    set_field(remote, pid, "Diameter", "2")
    set_field(remote, pid, "Depth", "3")
    set_field(remote, pid, "From end", "5")
    ui = at_rest(remote, pid)
    rco(remote, pid, "grab", f"out={WIN / 'trial-six-clicked.png'}")
    press(remote, pid, "Save")
    wait_for(lambda: status(remote, pid), lambda s: "Saved" in s, "Saved")
    return {
        "rows": rows(ui),
        "status": status(remote, pid),
        "volume": volume(ui),
        "fields": {k: field_after(remote, pid, k)[1] for k in ("Diameter", "Depth", "From end", "Angle")},
    }

def do_inspect_hole(remote, pid):
    ui0 = rco(remote, pid, "ui")
    hole_btn = [b for b in rows(ui0) if b.startswith("Hole 1")][0]
    press(remote, pid, hole_btn)
    ui = at_rest(remote, pid)
    return {"hole_row": hole_btn, "rows": rows(ui), "status": status(remote, pid), "volume": volume(ui)}

cmd = sys.argv[1]
if cmd == "trial-click":
    doc = WIN / "trial-six-clicked.solid.unchecked"
    doc.write_bytes((WIN / "six.solid.unchecked").read_bytes())
    res = run_window(TRIAL_ROOT, "trial-six-click", doc, do_click_six)
    print("RESULT trial-click:", json.dumps(res), flush=True)
    res2 = run_window(TRIAL_ROOT, "trial-six-reopen", doc, do_inspect_hole)
    print("RESULT trial-reopen:", json.dumps(res2), flush=True)
elif cmd == "trial-open-main":
    for tag, src in [("copy2", "main-six-copy2.solid.unchecked"), ("orig", "main-six-orig.solid.unchecked")]:
        doc = WIN / f"trial-opened-main-{tag}.solid.unchecked"
        doc.write_bytes((WIN / src).read_bytes())
        res = run_window(TRIAL_ROOT, f"trial-open-main-{tag}", doc, do_inspect_hole)
        print(f"RESULT trial-open-main-{tag}:", json.dumps(res), flush=True)
elif cmd == "main-open-main":
    for tag, src in [("copy2", "main-six-copy2.solid.unchecked"), ("orig", "main-six-orig.solid.unchecked")]:
        doc = WIN / f"main-opened-main-{tag}.solid.unchecked"
        doc.write_bytes((WIN / src).read_bytes())
        res = run_window(MAIN_ROOT, f"main-open-main-{tag}", doc, do_inspect_hole)
        print(f"RESULT main-open-main-{tag}:", json.dumps(res), flush=True)
