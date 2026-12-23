#!/usr/bin/env python3
"""Round 5 windows. Usage: python3 -I win_r5.py <step>
Hidden windows only, private data and lock folders, each ended with the
remote client's quit. Waits poll what can be observed, up to hang-seconds."""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ")
OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/win")
APP, REMOTE = ROOT / "target/release/solid", ROOT / "target/release/solid-remote"
HANG = int((ROOT / "tools/gate/hang-seconds").read_text().strip())
(OUT / "data").mkdir(exist_ok=True)
(OUT / "locks").mkdir(exist_ok=True)
ENV = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
           SOLID_DATA_DIR=str(OUT / "data"), SOLID_LOCK_DIR=str(OUT / "locks"))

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

def at_rest(pid):
    deadline = time.monotonic() + HANG
    prev, stable = None, 0
    while time.monotonic() < deadline:
        ui = rco(pid, "ui")
        busy = "checking exact geometry" in ui or "Rebuilding" in ui
        sig = (status(pid), tuple(re.findall(r'volume [0-9.]+ mm3', ui)))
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

def click(pid, x, y):
    for kind in ("move", "click"):
        rco(pid, "mouse", f"k={kind}", f"x={x}", f"y={y}", "wait=1")

def canvas(pid):
    node = rco(pid, "ui", "find", "role=canvas")
    return tuple(map(int, re.search(r"(\d+),(\d+) (\d+)x(\d+)", node).groups()))

def field_after(pid, label):
    """The text field that follows the static text `label` in the tree."""
    lines = rco(pid, "ui").splitlines()
    for k, l in enumerate(lines):
        if re.search(rf'static_text "{re.escape(label)}" ', l):
            for m in lines[k + 1:k + 3]:
                v = re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?', m)
                if v:
                    return v.group(1), v.group(2) or ""
    raise AssertionError(f"no field after {label}")

def set_field(pid, label, text):
    node, cur = field_after(pid, label)
    out = rco(pid, "ui", "type", f"node={node}", f"t={text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, out
    rco(pid, "key", "c=ReturnKey", "wait=1")
    wait_for(lambda: field_after(pid, label)[1], lambda v: v == text, f"{label} = {text}")
    at_rest(pid)

def volume(ui):
    v = re.findall(r"volume ([0-9.]+) mm3", ui)
    return v[-1] if v else None

def rows(ui):
    return [m for m in re.findall(r'button "([^"]+)"', ui) if re.match(r"(Hole|Circular|Extrude|Sketch)", m)]

def window(label, doc, fn):
    log = OUT / f"{label}.app.log"
    with log.open("w") as sink:
        p = subprocess.Popen([str(APP), "--remote", str(doc)], env=ENV, stdout=sink, stderr=sink)
        try:
            def ready():
                if p.poll() is not None:
                    raise AssertionError(f"{label} exited early {p.poll()}")
                return rc(p.pid, "ui")
            wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
            at_rest(p.pid)
            return fn(p.pid)
        finally:
            if p.poll() is None:
                rc(p.pid, "quit")
                p.wait(timeout=HANG)
            print(f"  window {label} pid {p.pid} ended by quit, exit {p.returncode}", flush=True)

def clicked(pid):
    press(pid, "Top")
    press(pid, "Fit")
    at_rest(pid)
    x, y, width, height = canvas(pid)
    click(pid, x + 8, y + 8)
    press(pid, "Hole")
    wait_for(lambda: rco(pid, "ui"), lambda u: "Click a flat or cylindrical face" in u, "the Hole's prompt")
    # The Top view (the XZ plane) after Fit, as the v0.34 demo works it: the six span
    # x -17..17, z 0..10, y -15.4..15.4. Click the original at x = 16, z = 5.
    spread = math.tan(math.radians(16))
    half = min(math.atan(spread * width / height), math.radians(16))
    scale = height * math.sin(half) / (1.08 * spread * math.hypot(34., 10., 30.78))
    click(pid, round(x + width / 2 + 16 * scale), round(y + height / 2))
    wait_for(lambda: rco(pid, "ui"), lambda u: "Created Hole 1" in u, "Created Hole 1")
    ui = at_rest(pid)
    (OUT / "clicked-created-ui.txt").write_text(ui)
    first = volume(ui)
    set_field(pid, "Diameter", "2")
    set_field(pid, "Depth", "3")
    set_field(pid, "From end", "5")
    ui = at_rest(pid)
    (OUT / "clicked-set-ui.txt").write_text(ui)
    rco(pid, "grab", f"out={OUT / 'clicked.png'}")
    press(pid, "Save")
    wait_for(lambda: status(pid), lambda s: "Saved" in s, "Saved")
    return {"created volume": first, "rows": rows(ui), "status": status(pid), "volume": volume(ui),
            "fields": {k: field_after(pid, k)[1] for k in ("Diameter", "Depth", "From end", "Angle")}}

def opened(pid):
    press(pid, [b for b in rows(rco(pid, "ui")) if b.startswith("Hole 1")][0])
    ui = at_rest(pid)
    return {"rows": rows(ui), "status": status(pid), "volume": volume(ui)}

step = sys.argv[1]
if step == "clicked":
    doc = OUT / "six-clicked.solid"
    doc.write_bytes((OUT / "six.solid").read_bytes())
    print("WIN clicked:", window("clicked", doc, clicked), flush=True)
    d = json.loads(doc.read_text())
    print("  saved Hole:", [i.get("hole") for i in d["items"] if "hole" in i], flush=True)
    print("WIN clicked reopened:", window("clicked-reopened", doc, opened), flush=True)
elif step in ("main-copy2", "main-orig"):
    doc = OUT / f"{step}-opened.solid"
    doc.write_bytes((OUT / ("main-six-copy2.solid" if step == "main-copy2" else "main-six-orig.solid")).read_bytes())
    print(f"WIN {step}:", window(step, doc, opened), flush=True)
