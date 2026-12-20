#!/usr/bin/env python3
"""Item 3(a) findings replay in hidden windows of trial (76b7c16f) and main (5caca27e):
1. F3A-1 (cyl_embed_h12_orig): RadialHole on Copy 1 (original) of cylinder embedded 4mm in plate, spacing 20->12.
   Hand: z=9.5 exact. main builds z=9.5 exact; trial silently jumps 4.0mm to z=5.5 exact!
2. F3A-2 (stock_wall): Centred Hole on Copy 2 of boss trimmed 4mm by stock wall, spacing 20->10.
   Hand: (-18,-5,19) exact. main refuses cleanly; trial silently jumps 2.0mm to (-20,-5,19) exact!
3. F3A-3 (mirror_cut_c2): RadialHole on Copy 2 of mirrored cylinder trimmed 2mm after Mirror, Keep false->true.
   Hand: z=14.0 exact. main refuses cleanly; trial silently jumps 2.0mm to z=16.0 exact!
Usage: python3 -I win_r2_3a_findings.py <trial|main>
"""
import json, os, re, subprocess, sys, time
from pathlib import Path

BUILD = sys.argv[1]
assert BUILD in ("trial", "main")
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/" + ("reviewS" if BUILD == "trial" else "reviewSm"))
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cs")
STOCKS = BASE / f"r2/stocks-{BUILD}"
OUT = BASE / f"r2/win-3a-{BUILD}"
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

def replay_case(tag, stock_name, repeat_btn, edit_fn, base_id, hole_id):
    work = OUT / f"{tag}.solid.unchecked"
    work.write_bytes((STOCKS / stock_name).read_bytes())
    res = {}
    def do_edit(pid):
        res["before"] = select_hole(pid)
        press(pid, repeat_btn)
        wait_at_rest(pid)
        edit_fn(pid)
        res["edit"] = select_hole(pid)
        save_snap(pid, work, OUT / f"{tag}-edit.solid.unchecked")
        press(pid, "Undo")
        wait_at_rest(pid)
        res["undo"] = select_hole(pid)
        save_snap(pid, work, OUT / f"{tag}-undo.solid.unchecked")
        press(pid, "Redo")
        wait_at_rest(pid)
        res["redo"] = select_hole(pid)
        save_snap(pid, work, OUT / f"{tag}-redo.solid.unchecked")
    run_window(f"{tag}-1", work, do_edit)
    def do_reopen(pid):
        res["reopen"] = select_hole(pid)
    run_window(f"{tag}-2", work, do_reopen)
    for k in ("edit", "undo", "redo"):
        res[f"m_{k}"] = measure(OUT / f"{tag}-{k}.solid.unchecked", base_id, hole_id)
    res["m_reopen"] = measure(work, base_id, hole_id)
    print(f"WIN_{tag.upper()} [{BUILD}]:")
    for k in ("before", "edit", "undo", "redo", "reopen"):
        print(f"  {k}: {res[k]}")
    for k in ("m_edit", "m_undo", "m_redo", "m_reopen"):
        print(f"  {k}: {res[k]}")

replay_case(
    "cyl_embed_h12",
    "3a-cyl-embed-h12-before.solid.unchecked",
    "Linear Pattern 1",
    lambda pid: edit_field(pid, find_param_by_label(pid, "Spacing"), "12"),
    6, 7,
)
replay_case(
    "stock_wall",
    "3a-stock-wall-before.solid.unchecked",
    "Linear Pattern 1",
    lambda pid: edit_field(pid, find_param_by_label(pid, "Spacing"), "10"),
    9, 10,
)
replay_case(
    "mirror_cut_c2",
    "3a-mirror-cut-c2-before.solid.unchecked",
    "Mirror 1",
    lambda pid: (rco(pid, "ui", "act", 'q=role=check_box name="Keep Original"', "toggle", "wait=1"), wait_at_rest(pid)),
    6, 7,
)
print(f"DONE_WIN_3A [{BUILD}]")
