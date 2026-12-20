#!/usr/bin/env python3
"""Item 1 hidden-window replays: 3 Mirror + 3 Circular joined-face cases + B deletion.
Usage: python3 -I win_replays.py <trial|main>
"""
import json, math, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewS" if BUILD == "trial" else "reviewSm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cs")
STOCKS = BASE / "win-stocks"
OUT = BASE / f"r2/win-replays-{BUILD}"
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
    data = json.loads(raw)
    nodes = data["trees"][0]["nodes"]
    return " | ".join(n.get("name", "") for n in nodes if n.get("name"))

def get_tree_buttons(pid):
    raw = rco(pid, "ui", "find", "role=button", "json=1")
    data = json.loads(raw)
    return [n.get("name", "") for n in data["trees"][0]["nodes"]]

def wait_at_rest(pid):
    """Wait until not rebuilding/checking AND status + volume text stay unchanged for 3 polls."""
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

def click_canvas_center(pid):
    node = rco(pid, "ui", "find", "role=canvas")
    cx, cy, width, height = map(int, re.search(r'(\d+),(\d+) (\d+)x(\d+)', node).groups())
    sx = cx + width // 2
    sy = cy + height // 2
    for k in ("move", "click"):
        rco(pid, "mouse", f"k={k}", f"x={sx}", f"y={sy}", "wait=1")

def find_node(pid, query):
    raw = rco(pid, "ui", "find", query, "json=1")
    data = json.loads(raw)
    nodes = data["trees"][0]["nodes"]
    assert len(nodes) >= 1, (query, raw)
    return nodes[0]

def find_param_by_label(pid, label_text):
    """Find paramN text field whose corresponding paramN_label equals label_text."""
    for idx in range(8):
        r = rc(pid, "ui", "find", f"path=param{idx}_label", "json=1")
        if r.returncode != 0:
            continue
        nodes = json.loads(r.stdout)["trees"][0]["nodes"]
        for n in nodes:
            if n.get("name") == label_text:
                return f"param{idx}"
    raise AssertionError(f"Could not find param field with label {label_text!r}")

def edit_field(pid, path, new_text):
    node = find_node(pid, f"path={path}")
    nid = node["id"]
    cur = node.get("value", "")
    out = rco(pid, "ui", "type", f"node={nid}", f"t={new_text}", "from=0", f"to={len(cur)}")
    assert "handled:" in out, (path, out)
    # N-364: read whole text back with json=1 before Return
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
            assert p.poll() == 0, f"{label} non-zero exit {p.poll()}"

def measure(path, base_id, root_id):
    r = subprocess.run([str(PROBE), "measure", str(path), str(base_id), str(root_id)], text=True, capture_output=True, check=True)
    return r.stdout.strip()

def save_doc(pid, work, snap):
    press(pid, "Save")
    wait_for(lambda: get_status(pid), lambda s: "Saved" in s, "Saved")
    snap.write_bytes(work.read_bytes())

def last_item_of(path, key):
    doc = json.loads(path.read_text())
    items = [it for it in doc["items"] if key in it]
    return items[-1]

def make_row_in_window(pid, row_kind, pick_xy, bounds):
    press(pid, "Front")
    press(pid, "Fit")
    click_front(pid, pick_xy[0], pick_xy[1], bounds)
    wait_for(lambda: rco(pid, "ui"), lambda t: "Selected: 1 face" in t, "Selected: 1 face")
    if row_kind == "Hole":
        press(pid, "Hole")
        wait_for(lambda: rco(pid, "ui"), lambda t: "Created Hole " in t, "Created Hole")
        wait_at_rest(pid)
        # Set diameter=2, depth=2 for crisp hand numbers
        d_path = find_param_by_label(pid, "Diameter")
        edit_field(pid, d_path, "2")
        h_path = find_param_by_label(pid, "Depth")
        edit_field(pid, h_path, "2")
    elif row_kind in ("Extrude", "Cut"):
        press(pid, "Sketch on Face")
        wait_for(lambda: rco(pid, "ui"), lambda t: 'button "Finish Sketch"' in t, "Sketch mode")
        wait_at_rest(pid)
        press(pid, "Centre Rectangle")
        click_front(pid, pick_xy[0], pick_xy[1], bounds)
        edit_field(pid, "sketch_size", "2 2")
        wait_for(lambda: rco(pid, "ui"), lambda t: "Added Centre Rectangle" in t, "Centre Rectangle")
        press(pid, "Finish Sketch")
        wait_for(lambda: rco(pid, "ui"), lambda t: 'button "Sketch on Face"' in t, "Exit sketch")
        wait_at_rest(pid)
        btn = "Extrude" if row_kind == "Extrude" else "Extrude Cut"
        press(pid, btn)
        wait_at_rest(pid)
        # Set Depth = 2
        p_path = find_param_by_label(pid, "Depth")
        edit_field(pid, p_path, "2")
    else:
        raise AssertionError(row_kind)

# 6 replays: (name, stock_file, bounds, base_id, row_kind, pick_xy, edit_spec)
CASES = [
    ("M1-across-hole",    "M1-across.solid",       ((-50., -50., 0.), (50., 50., 20.)), 6, "Hole",    (-10., -15.),      ("mirror_keep", "Mirror 1")),
    ("M2-overlap-ext",    "M2-overlap.solid",      ((-50., -50., 0.), (50., 50., 20.)), 6, "Extrude", (-14., -15.),      ("mirror_keep", "Mirror 1")),
    ("M3-whole-hole",     "M3-whole.solid",        ((-15., -20., 0.), (-5., -10., 20.)), 3, "Hole",   (-10., -15.),      ("mirror_keep", "Mirror 1")),
    ("C1-picked-hole",    "C1-picked-angle.solid", ((-50., -50., 0.), (50., 50., 20.)), 9, "Hole",    (15., -20.),       ("pat_field", "Circular Pattern 1", "Angle", "80")),
    ("C2-origin-ext",     "C2-origin-count.solid", ((-50., -50., 0.), (50., 50., 20.)), 6, "Extrude", (-3.5355, -24.7487), ("pat_field", "Circular Pattern 1", "Count", "3")),
    ("C3-picked-cut",     "C3-picked-angle2.solid",((-50., -50., 0.), (50., 50., 20.)), 9, "Cut",     (-9.8205, -22.9904), ("pat_field", "Circular Pattern 1", "Angle", "45")),
]

results = []
win_count = 0

for name, stock_file, bounds, base_id, row_kind, pick_xy, edit_spec in CASES:
    work = OUT / f"{name}{EXT}"
    work.write_bytes((STOCKS / stock_file).read_bytes())

    snap_made = OUT / f"{name}-1made{EXT}"
    snap_edit = OUT / f"{name}-2edit{EXT}"
    snap_undo = OUT / f"{name}-3undo{EXT}"
    snap_redo = OUT / f"{name}-4redo{EXT}"

    def session_main(pid):
        make_row_in_window(pid, row_kind, pick_xy, bounds)
        save_doc(pid, work, snap_made)
        st_made, vols_made, _ = wait_at_rest(pid)

        # Perform the joining edit
        if edit_spec[0] == "mirror_keep":
            press(pid, edit_spec[1])
            wait_for(lambda: rco(pid, "ui"), lambda t: "Keep Original" in t, "Keep Original")
            out = rco(pid, "ui", "act", 'q=role=check_box name="Keep Original"', "toggle", "wait=1")
            assert "handled:" in out, out
            wait_at_rest(pid)
        else:
            _, pat_name, fld_lbl, new_val = edit_spec
            press(pid, pat_name)
            wait_for(lambda: rco(pid, "ui"), lambda t: fld_lbl in t, fld_lbl)
            p_path = find_param_by_label(pid, fld_lbl)
            edit_field(pid, p_path, new_val)
        save_doc(pid, work, snap_edit)
        st_edit, vols_edit, _ = wait_at_rest(pid)

        # Select the dependent row to read its exact status sentence in UI
        doc_edit = json.loads(snap_edit.read_text())
        # For Hole, last item is Hole; for Extrude/Cut, sketch is second-to-last, extrude/cut is last
        row_item = doc_edit["items"][-1]
        row_name = row_item["name"]
        # Press the row button in tree (might have " !" or failure badge in name if failed)
        btns = get_tree_buttons(pid)
        matching = [b for b in btns if b == row_name or b.startswith(row_name + " ") or b.startswith(row_name + " —")]
        if matching:
            rc(pid, "ui", "act", f'q=role=button name="{matching[0]}"', "press", "wait=1")
            st_row_edit, vols_row_edit, _ = wait_at_rest(pid)
        else:
            st_row_edit, vols_row_edit = st_edit, vols_edit

        # Undo
        press(pid, "Undo")
        st_undo, vols_undo, _ = wait_at_rest(pid)
        save_doc(pid, work, snap_undo)

        # Redo
        press(pid, "Redo")
        st_redo, vols_redo, _ = wait_at_rest(pid)
        save_doc(pid, work, snap_redo)

        return dict(
            row_id=row_item["id"], row_name=row_name,
            st_made=st_made, vols_made=vols_made,
            st_edit=st_edit, vols_edit=vols_edit,
            st_row_edit=st_row_edit, vols_row_edit=vols_row_edit,
            tree_match=matching,
            st_undo=st_undo, vols_undo=vols_undo,
            st_redo=st_redo, vols_redo=vols_redo,
        )

    info = run_window(f"{name}-main", work, session_main)
    win_count += 1

    # Reopen saved file in a fresh window!
    def session_reopen(pid):
        st_open, vols_open, _ = wait_at_rest(pid)
        btns = get_tree_buttons(pid)
        rn = info["row_name"]
        matching = [b for b in btns if b == rn or b.startswith(rn + " ") or b.startswith(rn + " —")]
        if matching:
            rc(pid, "ui", "act", f'q=role=button name="{matching[0]}"', "press", "wait=1")
            st_sel, vols_sel, _ = wait_at_rest(pid)
        else:
            st_sel, vols_sel = st_open, vols_open
        return dict(st_open=st_open, vols_open=vols_open, st_sel=st_sel, vols_sel=vols_sel, tree_match=matching)

    reopen_info = run_window(f"{name}-reopen", snap_redo, session_reopen)
    win_count += 1

    rid = info["row_id"]
    m_made = measure(snap_made, base_id, rid)
    m_edit = measure(snap_edit, base_id, rid)
    m_undo = measure(snap_undo, base_id, rid)
    m_redo = measure(snap_redo, base_id, rid)

    rec = dict(
        build=BUILD, case=name, row_kind=row_kind, base_id=base_id, row_id=rid, row_name=info["row_name"],
        m_made=m_made, m_edit=m_edit, m_undo=m_undo, m_redo=m_redo,
        ui_edit_status=info["st_row_edit"], ui_edit_vols=info["vols_row_edit"],
        ui_edit_tree=info["tree_match"],
        ui_reopen_status=reopen_info["st_sel"], ui_reopen_vols=reopen_info["vols_sel"],
        ui_reopen_tree=reopen_info["tree_match"],
    )
    results.append(rec)
    print(f"REPLAY\t{BUILD}\t{name}\tmade=[{m_made}]\tedit=[{m_edit}]\tundo=[{m_undo}]\tredo=[{m_redo}]\tui_edit={info['st_row_edit']!r}\tui_reopen={reopen_info['st_sel']!r}", flush=True)

# Now B in a window: delete Mirror 1 alone, read failed row's text in the tree AND on the status line!
work_b = OUT / f"B-mirror{EXT}"
work_b.write_bytes((STOCKS / "B-mirror.solid").read_bytes())
snap_b_made = OUT / f"B-mirror-1made{EXT}"
snap_b_del = OUT / f"B-mirror-2del{EXT}"

def session_b(pid):
    make_row_in_window(pid, "Extrude", (20., -15.), ((-50., -50., 0.), (50., 50., 20.)))
    save_doc(pid, work_b, snap_b_made)
    press(pid, "Mirror 1")
    wait_at_rest(pid)
    press(pid, "Delete")
    wait_for(lambda: rco(pid, "ui"), lambda t: "Delete Mirror 1 only" in t, "Delete Mirror 1 only")
    press(pid, "Delete Mirror 1 only")
    st_after_del, vols_after_del, ui_after_del = wait_at_rest(pid)
    save_doc(pid, work_b, snap_b_del)
    # Read all tree button texts (both Sketch 3 and Extrude 3!)
    btns = get_tree_buttons(pid)
    tree_rows = [b for b in btns if any(k in b for k in ("Sketch 3", "Extrude 3", "Mirror"))]
    # Select Sketch 3 row to read its status line!
    sk_btn = [b for b in btns if b.startswith("Sketch 3")][0]
    rco(pid, "ui", "act", f'q=role=button name="{sk_btn}"', "press", "wait=1")
    st_sk, vols_sk, _ = wait_at_rest(pid)
    # Also select Extrude 3 row to read its status line!
    ex_btn = [b for b in btns if b.startswith("Extrude 3")][0]
    rco(pid, "ui", "act", f'q=role=button name="{ex_btn}"', "press", "wait=1")
    st_ex, vols_ex, _ = wait_at_rest(pid)
    return dict(
        st_after_del=st_after_del, vols_after_del=vols_after_del,
        tree_rows=tree_rows,
        sk_btn=sk_btn, st_sk=st_sk,
        ex_btn=ex_btn, st_ex=st_ex,
    )

b_info = run_window("B-mirror-del", work_b, session_b)
win_count += 1
doc_b = json.loads(snap_b_del.read_text())
b_root = doc_b["items"][-1]["id"]
b_meas = measure(snap_b_del, 5, b_root)
print(f"REPLAY_B\t{BUILD}\ttree={b_info['tree_rows']}\tsk_btn={b_info['sk_btn']!r}\tst_sk={b_info['st_sk']!r}\tex_btn={b_info['ex_btn']!r}\tst_ex={b_info['st_ex']!r}\tst_del={b_info['st_after_del']!r}\tmeas=[{b_meas}]", flush=True)

(OUT / "summary.json").write_text(json.dumps(dict(build=BUILD, windows=win_count, replays=results, b=b_info, b_meas=b_meas), indent=2))
print(f"WIN_REPLAYS_DONE\t{BUILD}\twindows={win_count}", flush=True)
