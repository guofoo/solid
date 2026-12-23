#!/usr/bin/env python3
"""Review DR Item 7 hidden windows: three bosses with spacing typed 15 -> 12 -> 10.
Usage: python3 -I win_item7.py <trial|main>
Hidden windows only, private data/lock dirs, ended only via solid-remote quit."""
import json, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewQ" if BUILD == "trial" else "reviewQm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr")
WIN = BASE / f"win/three-{BUILD}"
WIN.mkdir(parents=True, exist_ok=True)
(WIN / "data").mkdir(exist_ok=True)
(WIN / "locks").mkdir(exist_ok=True)

APP, REMOTE = ROOT / "target/release/solid", ROOT / "target/release/solid-remote"
HANG = int((Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/tools/gate/hang-seconds").read_text().strip() or "90"))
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

def field_after(pid, label):
    # Read full value via json=1 (decision N-364)
    all_fields = nodes(pid, "role=text_field")
    lines = rco(pid, "ui").splitlines()
    for k, l in enumerate(lines):
        if re.search(rf'static_text "{re.escape(label)}" ', l):
            for m in lines[k + 1:k + 3]:
                v = re.search(r"#([a-f0-9]+) text_field", m)
                if v:
                    nid = v.group(1)
                    full = next((n.get("value", "") for n in all_fields if n.get("id") == nid), "")
                    return nid, full
    raise AssertionError(f"no field after {label}")

def set_field(pid, label, text):
    nid, cur = field_after(pid, label)
    out = rco(pid, "ui", "type", f"node={nid}", f"t={text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, out
    _, back = field_after(pid, label)
    assert back == text, f"readback {back!r} != {text!r}"
    rco(pid, "key", "c=ReturnKey", "wait=1")
    wait_for(lambda: field_after(pid, label)[1], lambda v: v == text, f"{label}={text}")
    at_rest(pid)

def inspect_hole(pid):
    btns = [b for b in buttons(pid) if b == "Hole 1" or b.startswith("Hole 1 ")]
    assert btns, buttons(pid)
    press(pid, btns[0])
    ui = at_rest(pid)
    vols = re.findall(r"volume ([0-9.]+) mm3", ui)
    return {"row": btns[0], "status": status(pid), "volume": vols[-1] if vols else None}

src = BASE / f"win/three-bosses-{BUILD}-sp15.solid.unchecked"
doc = WIN / f"three-bosses-{BUILD}-win.solid.unchecked"
doc.write_bytes(src.read_bytes())

log = WIN / f"three-{BUILD}.app.log"
with log.open("w") as sink:
    p = subprocess.Popen([str(APP), "--remote", str(doc)], env=ENV, stdout=sink, stderr=sink)
    try:
        def ready():
            if p.poll() is not None:
                raise AssertionError(f"exited early {p.poll()}")
            return rc(p.pid, "ui")
        wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
        at_rest(p.pid)
        res = {}
        res["sp15"] = inspect_hole(p.pid)
        for sp in ("12", "10"):
            press(p.pid, "Linear Pattern 1")
            at_rest(p.pid)
            set_field(p.pid, "Spacing", sp)
            res[f"sp{sp}"] = inspect_hole(p.pid)
        rco(p.pid, "grab", f"out={WIN / f'three-{BUILD}-sp10.png'}")
        press(p.pid, "Save")
        wait_for(lambda: status(p.pid), lambda s: "Saved" in s, "Saved")
        print(f"RESULT three-{BUILD}:", json.dumps(res), flush=True)
    finally:
        if p.poll() is None:
            rc(p.pid, "quit")
            p.wait(timeout=HANG)
        print(f"WINDOW three-{BUILD} pid={p.pid} ended_by=quit exit={p.returncode}", flush=True)
