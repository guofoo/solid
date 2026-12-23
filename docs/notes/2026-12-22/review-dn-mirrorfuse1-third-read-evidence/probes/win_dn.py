#!/usr/bin/env python3
"""Review DN windows. Usage: python3 -I win_dn.py <trial|main>
Hidden windows only; each ended with the remote client's quit. Polls observed state (no fixed sleeps as waits)."""
import json, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewQ" if BUILD == "trial" else "reviewQm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dn")
STOCKS = BASE / "tables/stocks-main"
OUT = BASE / f"tables/win-{BUILD}"
PROBE = ROOT / "target/release/examples/dnprobe"
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = int((Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ/tools/gate/hang-seconds").read_text().strip() or "90"))

OUT.mkdir(parents=True, exist_ok=True)
(OUT / "data").mkdir(exist_ok=True)
(OUT / "locks").mkdir(exist_ok=True)
ENV = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
           SOLID_DATA_DIR=str(OUT / "data"), SOLID_LOCK_DIR=str(OUT / "locks"))
PIDS = []

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + HANG
    last = None
    while time.monotonic() < deadline:
        last = fn()
        if pred(last):
            return last
        time.sleep(0.1)
    raise AssertionError(f"waited {HANG}s for {desc}; last={str(last)[:400]}")

def rc(pid, *args):
    return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True)

def rco(pid, *args):
    r = rc(pid, *args)
    if r.returncode != 0:
        raise AssertionError(f"remote {args} rc={r.returncode} {r.stderr}")
    return r.stdout

def nodes(pid, q):
    r = rc(pid, "ui", "find", q, "json=1")
    if r.returncode != 0:
        return []
    return json.loads(r.stdout)["trees"][0]["nodes"]

def status(pid):
    return " | ".join(n.get("name", "") for n in nodes(pid, "path=status") if n.get("name"))

def buttons(pid):
    return [n.get("name", "") for n in nodes(pid, "role=button")]

def at_rest(pid):
    deadline = time.monotonic() + HANG
    prev, stable = None, 0
    while time.monotonic() < deadline:
        ui = rco(pid, "ui")
        busy = ("checking exact geometry" in ui) or ("Rebuilding" in ui)
        sig = (status(pid), tuple(re.findall(r'"([^"]*mm3[^"]*)"', ui)))
        if not busy and sig == prev:
            stable += 1
            if stable >= 3:
                return sig[0], list(sig[1]), ui
        else:
            stable, prev = 0, sig
        time.sleep(0.1)
    raise AssertionError(f"waited {HANG}s for rest; last={prev}")

def press(pid, name):
    out = rco(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    assert "handled:" in out, (name, out)

def param(pid, label):
    for i in range(10):
        for n in nodes(pid, f"path=param{i}_label"):
            if n.get("name") == label:
                return f"param{i}"
    raise AssertionError(f"no field {label}")

def edit_field(pid, path, text):
    n = nodes(pid, f"path={path}")[0]
    cur = n.get("value", "")
    out = rco(pid, "ui", "type", f"node={n['id']}", f"t={text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, out
    back = nodes(pid, f"path={path}")[0].get("value")
    assert back == text, f"readback {back!r} != {text!r}"
    rco(pid, "key", "c=ReturnKey", "wait=1")
    at_rest(pid)

def hole_row(pid, name="Hole 1"):
    b = [x for x in buttons(pid) if x == name or x.startswith(name + " ")]
    assert b, buttons(pid)
    rco(pid, "ui", "act", f'q=role=button name="{b[0]}"', "press", "wait=1")
    st, vols, ui = at_rest(pid)
    lines = ui.splitlines()
    props = []
    for k, l in enumerate(lines):
        m = re.search(r'static_text "([^"]+)" \d', l)
        if m and m.group(1) in ("X", "Y", "From end", "Angle", "Diameter", "Depth") and k + 1 < len(lines):
            v = re.search(r'text_field ="([^"]*)"', lines[k + 1])
            if v and "offscreen" not in lines[k + 1]:
                props.append(f"{m.group(1)}={v.group(1)}")
        if "Centred on face" in l or "Size (mm)" in l:
            props.append(re.search(r'"([^"]+)"', l).group(1))
    return {"row": b[0], "status": st, "vols": vols, "props": props}

def window(label, doc, fn):
    log = OUT / f"{label}.app.log"
    with log.open("w") as sink:
        p = subprocess.Popen([str(APP), "--remote", str(doc)], env=ENV, stdout=sink, stderr=sink)
        PIDS.append(p.pid)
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
                p.wait()
            print(f"  window {label} pid {p.pid} ended by quit, exit {p.returncode}")

def save_snap(pid, work, snap):
    press(pid, "Save")
    wait_for(lambda: status(pid), lambda s: "Saved" in s, "Saved")
    snap.write_bytes(work.read_bytes())

def measure(path, base, hole):
    return subprocess.run([str(PROBE), "load", str(OUT / "load.tmp"), str(path), str(base), str(hole)],
                          text=True, capture_output=True, check=True).stdout.strip().split("\t", 1)[1]

def replay(tag, stock, repeat_btn, edit, base, hole):
    work = OUT / f"{tag}.solid.unchecked"
    work.write_bytes((STOCKS / stock).read_bytes())
    res = {}
    def first(pid):
        res["made"] = hole_row(pid)
        press(pid, repeat_btn); at_rest(pid)
        edit(pid)
        res["edit"] = hole_row(pid)
        save_snap(pid, work, OUT / f"{tag}-edit.solid.unchecked")
        press(pid, "Undo"); at_rest(pid)
        res["undo"] = hole_row(pid)
        save_snap(pid, work, OUT / f"{tag}-undo.solid.unchecked")
        press(pid, "Redo"); at_rest(pid)
        res["redo"] = hole_row(pid)
        save_snap(pid, work, OUT / f"{tag}-redo.solid.unchecked")
    window(f"{tag}-1", work, first)
    window(f"{tag}-2", work, lambda pid: res.__setitem__("reopen", hole_row(pid)))
    print(f"WIN {tag} [{BUILD}]")
    for k in ("made", "edit", "undo", "redo", "reopen"):
        r = res[k]
        print(f"  {k}: row={r['row']!r} status={r['status']!r} vols={r['vols']} props={r['props']}")
    for k in ("edit", "undo", "redo"):
        print(f"  file after {k}: {measure(OUT / f'{tag}-{k}.solid.unchecked', base, hole)}")
    print(f"  file reopened: {measure(work, base, hole)}")

def three_bosses():
    work = OUT / "three.solid.unchecked"
    work.write_bytes((STOCKS / "w_three_bosses.solid.unchecked").read_bytes())
    def run(pid):
        out = {"made": hole_row(pid)}
        rco(pid, "grab", f"out={OUT / 'three-made.png'}")
        for sp in ("15", "12", "10"):
            press(pid, "Linear Pattern 1"); at_rest(pid)
            edit_field(pid, param(pid, "Spacing"), sp)
            st, vols, ui = at_rest(pid)
            out[f"sp{sp}"] = hole_row(pid)
            out[f"sp{sp}"]["tree"] = [b for b in buttons(pid) if re.match(r"(Hole|Linear|Extrude|Sketch)", b)]
            rco(pid, "grab", f"out={OUT / f'three-sp{sp}.png'}")
        save_snap(pid, work, OUT / "three-sp10.solid.unchecked")
        return out
    out = window("three", work, run)
    print(f"WIN three_bosses [{BUILD}]")
    for k, r in out.items():
        print(f"  {k}: {r}")
    print(f"  file at 10: {measure(OUT / 'three-sp10.solid.unchecked', *IDS['w_three_bosses'])}")

IDS = {}
for line in (STOCKS / "ids.tsv").read_text().splitlines():
    f = line.split("\t")
    IDS[f[0]] = (int(f[1].split("=")[1]), int(f[2].split("=")[1]))
which = sys.argv[2:] or ["cyl", "wall", "mirror", "three"]
if "cyl" in which:
    replay("cyl_embed_h12", "w_cyl_embed_h12.solid.unchecked", "Linear Pattern 1",
           lambda pid: edit_field(pid, param(pid, "Spacing"), "12"), *IDS["w_cyl_embed_h12"])
if "wall" in which:
    replay("stock_wall", "w_stock_wall.solid.unchecked", "Linear Pattern 1",
           lambda pid: edit_field(pid, param(pid, "Spacing"), "10"), *IDS["w_stock_wall"])
if "mirror" in which:
    def keep(pid):
        rco(pid, "ui", "act", 'q=role=check_box name="Keep Original"', "toggle", "wait=1")
        at_rest(pid)
    replay("mirror_cut2mm", "w_mirror_cut2mm.solid.unchecked", "Mirror 1", keep, *IDS["w_mirror_cut2mm"])
if "three" in which:
    three_bosses()
if "s1" in which:
    work = OUT / "s1.solid.unchecked"
    work.write_bytes((BASE / "tables/s1-main/S1x_circ6_R12_gap2_copy2.solid.unchecked").read_bytes())
    r = window("s1", work, lambda pid: hole_row(pid))
    print(f"WIN s1 circ6 R12 radial on copy 2 [{BUILD}]: {r}")
if "dump" in which:
    work = OUT / "dump.solid.unchecked"
    work.write_bytes((STOCKS / "w_stock_wall.solid.unchecked").read_bytes())
    def d(pid):
        hole_row(pid)
        (OUT / "dump-ui.txt").write_text(rco(pid, "ui"))
        (OUT / "dump-help.txt").write_text(rco(pid, "help"))
    window("dump", work, d)
print("PIDS", PIDS)
