#!/usr/bin/env python3
"""Items 3(c), 3(d), and 3(e) in hidden windows of trial (76b7c16f) and main (5caca27e).
Usage: python3 -I win_r2_3cde.py <trial|main>
"""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewS" if BUILD == "trial" else "reviewSm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cs")
STOCKS = BASE / f"r2/stocks-{BUILD}"
STOCKS_3E = BASE / f"r2/3e-stocks-{BUILD}"
OUT = BASE / f"r2/win-3cde-{BUILD}"
PROBE = ROOT / "target/release/cs-probe"
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = 90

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

def select_prefix(pid, prefix):
    btns = get_buttons(pid)
    m = [b for b in btns if b == prefix or b.startswith(prefix + " ")]
    assert m, (prefix, btns)
    press(pid, m[0])
    st, vols, _ = wait_at_rest(pid)
    return m[0], st, vols

def read_params(pid):
    out = {}
    for idx in range(8):
        rl = rc(pid, "ui", "find", f"path=param{idx}_label", "json=1")
        rv = rc(pid, "ui", "find", f"path=param{idx}", "json=1")
        if rl.returncode == 0 and rv.returncode == 0:
            nl = json.loads(rl.stdout)["trees"][0]["nodes"]
            nv = json.loads(rv.stdout)["trees"][0]["nodes"]
            if nl and nv:
                lbl = nl[0].get("name", "")
                val = nv[0].get("value", nv[0].get("name", ""))
                if lbl:
                    out[lbl] = val
    return out

def click_front(pid, wx, wy, bounds):
    node = rco(pid, "ui", "find", "role=canvas")
    cx, cy, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
    lo, hi = bounds
    mid_x = (lo[0] + hi[0]) / 2.0
    mid_y = (lo[1] + hi[1]) / 2.0
    mid_z = (lo[2] + hi[2]) / 2.0
    diag = math.dist(lo, hi)
    fov = math.radians(32.0)
    scale = math.tan(fov / 2.0)
    half_y = fov / 2.0
    half_x = math.atan(scale * (width / height))
    dist = 0.54 * diag / math.sin(min(half_x, half_y))
    dz = hi[2] - mid_z
    depth = dist - dz
    sx = round(cx + width / 2.0 + (wx - mid_x) / (depth * scale) * (height / 2.0))
    sy = round(cy + height / 2.0 - (wy - mid_y) / (depth * scale) * (height / 2.0))
    for ev in ("move", "click"):
        rco(pid, "mouse", f"k={ev}", f"x={sx}", f"y={sy}", "wait=1")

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

# === 3(c): Sketch 3 and Plane 1 on Copy 2 of Linear Pattern 1 ===
work_3c = OUT / "3c.solid.unchecked"
work_3c.write_bytes((STOCKS / "3c-sketch-plane.solid.unchecked").read_bytes())

def do_3c(pid):
    out = {}
    out["init_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["init_pl"] = select_prefix(pid, "Plane 1")[:2]

    # Suppress Linear Pattern 1
    press(pid, "Linear Pattern 1")
    wait_at_rest(pid)
    rco(pid, "ui", "act", 'q=role=check_box name="Suppressed"', "toggle", "wait=1")
    wait_at_rest(pid)
    out["sup_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["sup_pl"] = select_prefix(pid, "Plane 1")[:2]

    # Undo suppress
    press(pid, "Undo")
    wait_at_rest(pid)
    out["unsup_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["unsup_pl"] = select_prefix(pid, "Plane 1")[:2]

    # Rename Linear Pattern 1 via document edit? Let's check if Rename button exists; if not, test delete directly, then test renamed copy in a second window!
    btns = get_buttons(pid)
    out["has_rename"] = "Rename" in btns

    # Delete Linear Pattern 1 alone
    press(pid, "Linear Pattern 1")
    wait_at_rest(pid)
    press(pid, "Delete")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Delete Linear Pattern 1 only" in t, "Delete Linear Pattern 1 only")
    press(pid, "Delete Linear Pattern 1 only")
    wait_at_rest(pid)
    out["del_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["del_pl"] = select_prefix(pid, "Plane 1")[:2]

    # Undo delete
    press(pid, "Undo")
    wait_at_rest(pid)
    out["undo_del_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["undo_del_pl"] = select_prefix(pid, "Plane 1")[:2]
    return out

res_3c = run_window("3c-main", work_3c, do_3c)
print(f"WIN_3C [{BUILD}]: {json.dumps(res_3c, indent=2)}")

# Also test 3(c) with renamed pattern ("Boss Row") removed alone, and Undo past it!
work_3c_ren = OUT / "3c-renamed.solid.unchecked"
doc_ren = json.loads((STOCKS / "3c-sketch-plane.solid.unchecked").read_text())
for it in doc_ren["items"]:
    if it["name"] == "Linear Pattern 1":
        it["name"] = "Boss Row"
work_3c_ren.write_text(json.dumps(doc_ren, indent=2))

def do_3c_ren(pid):
    out = {}
    press(pid, "Boss Row")
    wait_at_rest(pid)
    press(pid, "Delete")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Delete Boss Row only" in t, "Delete Boss Row only")
    press(pid, "Delete Boss Row only")
    wait_at_rest(pid)
    out["del_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["del_pl"] = select_prefix(pid, "Plane 1")[:2]
    press(pid, "Undo")
    wait_at_rest(pid)
    out["undo_sk"] = select_prefix(pid, "Sketch 3")[:2]
    out["undo_pl"] = select_prefix(pid, "Plane 1")[:2]
    return out

res_3c_ren = run_window("3c-ren", work_3c_ren, do_3c_ren)
print(f"WIN_3C_RENAMED [{BUILD}]: {json.dumps(res_3c_ren, indent=2)}")

# === 3(d): What the Hole panel / Linear Pattern offers on joined vs unjoined face ===
def check_3d(tag, fname):
    w = OUT / f"3d-{tag}.solid.unchecked"
    w.write_bytes((STOCKS / fname).read_bytes())
    def fn(pid):
        hbtn, hst, _ = select_prefix(pid, "Hole 1")
        hparams = read_params(pid)
        btns = get_buttons(pid)
        has_lp = "Linear Pattern" in btns
        lp_info = None
        if has_lp:
            press(pid, "Linear Pattern")
            st_lp, vols_lp, ui_lp = wait_at_rest(pid)
            lp_params = read_params(pid)
            lp_info = dict(status=st_lp, params=lp_params, vols=vols_lp)
        return dict(hole_btn=hbtn, hole_status=hst, hole_params=hparams, has_lp=has_lp, lp=lp_info)
    r = run_window(f"3d-{tag}", w, fn)
    print(f"WIN_3D_{tag.upper()} [{BUILD}]: {json.dumps(r)}")

check_3d("unjoined", "3d-unjoined-hole.solid.unchecked")
check_3d("new_on_joined", "3d-new-on-joined-hole.solid.unchecked")
check_3d("marked_joined", "3d-marked-joined-hole.solid.unchecked")

# === 3(e): Follow advice in window on trial (Two Edges + Up to Face) ===
if BUILD == "trial":
    # 1. Two edges failing Hole 1 -> Press Use Pick -> click joined top face at (0, -15, 20)
    w_e1 = OUT / "3e-twoedges.solid.unchecked"
    w_e1.write_bytes((STOCKS_3E / "3e-twoedges-lin1d.solid.unchecked").read_bytes())
    def do_3e_edges(pid):
        b0, st0, v0 = select_prefix(pid, "Hole 1")
        btns0 = get_buttons(pid)
        has_use_pick = "Use Pick" in btns0
        res = dict(before=(b0, st0, v0), has_use_pick=has_use_pick)
        if has_use_pick:
            press(pid, "Use Pick")
            st_arm, _, _ = wait_at_rest(pid)
            res["armed"] = st_arm
            press(pid, "Front")
            press(pid, "Fit")
            click_front(pid, 0.0, -15.0, ((-50., -50., 0.), (50., 50., 20.)))
            st_after, v_after, _ = wait_at_rest(pid)
            b1, st1, v1 = select_prefix(pid, "Hole 1")
            res["after"] = (b1, st1, v1)
        return res
    print("WIN_3E_TWOEDGES [trial]:", json.dumps(run_window("3e-edges", w_e1, do_3e_edges), indent=2))

    # 2. Up to Face failing Extrude 3 -> click joined top face at (-10, -15, 20) & set End = Up to Face!
    w_e2 = OUT / "3e-uptoface.solid.unchecked"
    w_e2.write_bytes((STOCKS_3E / "3e-uptoface-mirror.solid.unchecked").read_bytes())
    def do_3e_up(pid):
        b0, st0, v0 = select_prefix(pid, "Extrude 3")
        btns0 = [b for b in get_buttons(pid) if any(k in b for k in ("Pick", "Face", "Replace", "End", "Up"))]
        res = dict(before=(b0, st0, v0), relevant_btns=btns0)
        # Follow advice: "Pick a flat face and set End to Up to Face again."
        press(pid, "Front")
        press(pid, "Fit")
        click_front(pid, -10.0, -15.0, ((-50., -50., 0.), (50., 50., 20.)))
        st_pick, _, _ = wait_at_rest(pid)
        res["after_click"] = st_pick
        # Select Extrude 3 again? Wait: clicking a face in viewport might deselect Extrude 3 or keep panel; check buttons!
        if "Up to Face" in get_buttons(pid):
            press(pid, "Up to Face")
            wait_at_rest(pid)
        else:
            # Check dropdown or combo box for End
            raw = rco(pid, "ui", "find", "role=combo_box", "json=1")
            res["combos"] = raw[:500]
        b1, st1, v1 = select_prefix(pid, "Extrude 3")
        res["after"] = (b1, st1, v1)
        return res
    print("WIN_3E_UPTOFACE [trial]:", json.dumps(run_window("3e-up", w_e2, do_3e_up), indent=2))

print(f"DONE_WIN_3CDE [{BUILD}]")
