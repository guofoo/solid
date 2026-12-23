#!/usr/bin/env python3
"""
Review DT — Items 6 and 7: Hidden-window verification on trial (frameM) and main (runE).
Never uses kill/pkill/timeout; stops every window only with solid-remote <pid> quit.
"""
import contextlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt")
TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/frameM")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/runE")
HANG_SECONDS = 900

def get_nodes(ui_json):
    nodes = []
    for t in ui_json.get("trees", []):
        nodes.extend(t.get("nodes", []))
    return nodes

def ui_info(ui_json):
    """Extract tree items, status bar, and properties panel text."""
    nodes = get_nodes(ui_json)
    tree = []
    status = []
    props = []
    fields = []
    for n in nodes:
        path = n.get("path", "")
        role = n.get("role", "")
        name = n.get("name", "")
        text = n.get("text", "")
        val = n.get("value", "")
        nid = n.get("id", "")
        bounds = n.get("bounds", [0, 0, 0, 0])
        x = bounds[0] if bounds else 0
        y = bounds[1] if bounds else 0
        display = text or val or name
        if not display:
            continue
        if role == "text_field":
            fields.append((nid, name, val or text, path))
        if y >= 780 and x < 920:
            status.append(display)
        elif x < 235 and y >= 170 and y < 745:
            tree.append((nid, role, display))
        elif x >= 1070 and y >= 130:
            props.append((nid, role, display))
    return {"tree": tree, "status": status, "props": props, "fields": fields, "nodes": nodes}

def wait_until(fn, pred, desc, max_iters=600):
    last = None
    deadline = time.monotonic() + HANG_SECONDS
    for _ in range(max_iters):
        if time.monotonic() >= deadline:
            break
        last = fn()
        if pred(last):
            return last
        time.sleep(0.05)
    raise AssertionError(f"wait_until failed for {desc}: last={last}")

class HiddenWindow:
    def __init__(self, root: Path, doc_path: Path, label: str):
        self.root = root
        self.app = root / "target/release/solid"
        self.remote = root / "target/release/solid-remote"
        self.doc_path = doc_path
        self.label = label
        self.data_dir = OUT / f"win_data_{label}"
        self.lock_dir = OUT / f"win_lock_{label}"
        self.data_dir.mkdir(parents=True, exist_ok=True)
        self.lock_dir.mkdir(parents=True, exist_ok=True)
        self.log_path = OUT / f"win_{label}.log"
        self.proc = None

    def remote_raw(self, *args):
        return subprocess.run(
            [str(self.remote), str(self.proc.pid), *args],
            text=True, capture_output=True
        )

    def rc(self, *args):
        res = self.remote_raw(*args)
        if res.returncode != 0:
            raise RuntimeError(f"solid-remote {args} failed ({res.returncode}): {res.stderr}")
        return res.stdout

    def ui_json(self):
        return json.loads(self.rc("ui", "json=1"))

    def info(self):
        return ui_info(self.ui_json())

    def press_node(self, nid):
        out = self.rc("ui", "act", f"node={nid}", "press", "wait=1")
        assert "handled:" in out, f"press node {nid}: {out}"
        return out

    def press_button(self, name):
        out = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in out, f"press button {name}: {out}"
        return out

    def select_tree_button(self, prefix):
        inf = self.info()
        for nid, role, disp in inf["tree"]:
            if role == "button" and (disp == prefix or disp.startswith(prefix + " ")):
                self.press_node(nid)
                return nid
        raise AssertionError(f"Tree button {prefix!r} not found in {inf['tree']}")

    def grab(self, name):
        p = OUT / f"frame_{name}.png"
        self.rc("grab", f"out={p}")
        return p

@contextlib.contextmanager
def open_window(root: Path, doc_path: Path, label: str, wait_ready=True):
    w = HiddenWindow(root, doc_path, label)
    env = dict(
        os.environ,
        MAKEPAD_HIDE_WINDOWS="1",
        MAKEPAD_WINDOW="1320x820@1",
        SOLID_DATA_DIR=str(w.data_dir),
        SOLID_LOCK_DIR=str(w.lock_dir),
    )
    t_start = time.strftime("%Y-%m-%d %H:%M:%S %Z")
    with w.log_path.open("w") as sink:
        w.proc = subprocess.Popen(
            [str(w.app), "--remote", str(doc_path)],
            env=env, stdout=sink, stderr=sink
        )
        try:
            if wait_ready:
                wait_until(
                    lambda: w.remote_raw("ui"),
                    lambda r: r.returncode == 0 and "3D view" in r.stdout,
                    f"{label} ready",
                )
            yield w
        finally:
            if w.proc.poll() is None:
                res = w.remote_raw("quit")
                w.proc.wait()
                t_end = time.strftime("%Y-%m-%d %H:%M:%S %Z")
                print(f"[WINDOW CLOSED] label={label} pid={w.proc.pid} quit_rc={res.returncode} proc_rc={w.proc.returncode} start={t_start} end={t_end}")
                assert w.proc.returncode == 0, f"{label} exited with {w.proc.returncode}"

def show_state(inf, label):
    print(f"--- {label} ---")
    print("  STATUS:", inf["status"])
    print("  TREE:  ", [(r, d) for _, r, d in inf["tree"]])
    print("  PROPS: ", [(r, d) for _, r, d in inf["props"]])
    print("  FIELDS:", [(nid, nm, v) for nid, nm, v, _ in inf["fields"]])

def is_settled(inf):
    all_s = " ".join(inf["status"] + [d for _, _, d in inf["tree"]] + [d for _, _, d in inf["props"]]).lower()
    return "checking exact" not in all_s and "building" not in all_s

def run_all():
    print("============================================================")
    print("ITEM 6A & 7: Trial window on ex2_f3_2.5mm (refused -> 1.5 -> Undo -> Redo)")
    print("============================================================")
    f3_trial_copy = OUT / "win_f3_trial_edit.solid"
    shutil.copy2(OUT / "ex2_f3_2.5mm_trial.solid", f3_trial_copy)

    with open_window(TRIAL_ROOT, f3_trial_copy, "trial_f3_open_edit", wait_ready=False) as w:
        # Item 7: poll UI from the very first frame until settled!
        polls = []
        distinct = []
        building_frames = 0
        grabbed_building = False
        for step in range(150):
            r = w.remote_raw("ui", "json=1")
            if r.returncode != 0:
                time.sleep(0.02)
                continue
            inf = ui_info(json.loads(r.stdout))
            tree_s = " | ".join(d for _, _, d in inf["tree"])
            stat_s = " | ".join(inf["status"])
            prop_s = " | ".join(d for _, _, d in inf["props"])
            snap = f"STATUS=[{stat_s}] TREE=[{tree_s}] PROPS=[{prop_s}]"
            polls.append((step, snap))
            if not distinct or distinct[-1] != snap:
                distinct.append(snap)
            if not is_settled(inf):
                building_frames += 1
                if not grabbed_building:
                    w.grab("item7_building_open")
                    grabbed_building = True
            else:
                if "inner corners" in snap.lower() or "failed" in snap.lower() or "shell 1" in snap.lower():
                    if len(polls) >= 3:
                        break
            time.sleep(0.03)
        print(f"Item 7 (open f3_2.5): {len(polls)} remote frames polled, {building_frames} while building/checking, {len(distinct)} distinct states:")
        for i, s in enumerate(distinct):
            print(f"  state {i}: {s}")

        # Grab settled refused frame
        w.grab("trial_f3_refused")
        inf = wait_until(w.info, is_settled, "settled refused f3")
        show_state(inf, "trial_f3_refused_initial")

        # Select Part 1 to verify mass properties (part before the Shell is shown!)
        w.select_tree_button("Part 1")
        time.sleep(0.1)
        inf_part = wait_until(w.info, is_settled, "Part 1 selected")
        show_state(inf_part, "trial_f3_part1_selected")
        w.grab("trial_f3_part1_selected")

        # Select Shell 1 to read full refusal and edit wall thickness
        w.select_tree_button("Shell 1")
        time.sleep(0.1)
        inf_sh = wait_until(w.info, is_settled, "Shell 1 selected")
        show_state(inf_sh, "trial_f3_shell1_selected")

        # Find wall thickness text_field ("2.5")
        wall_field = None
        for nid, nm, val, path in inf_sh["fields"]:
            if val.strip() in ("2.5", "2.50", "2.500"):
                wall_field = (nid, val)
                break
        assert wall_field is not None, f"Wall field not found in {inf_sh['fields']}"
        wid, wval = wall_field
        # Replace "2.5" with "1.5" and read back full value with json=1 before Return
        w.rc("ui", "type", f"node={wid}", "t=1.5", "from=0", f"to={len(wval)}")
        inf_chk = w.info()
        got_val = next((v for nid, _, v, _ in inf_chk["fields"] if nid == wid), "")
        print(f"Thickness field read-back before Return: {got_val!r}")
        assert got_val.strip() == "1.5"
        w.rc("key", "c=ReturnKey", "wait=1")

        # Wait for recovery and select Part 1 to check recovered volume!
        wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" not in " ".join(i["status"] + [d for _, _, d in i["tree"]] + [d for _, _, d in i["props"]]).lower(),
            "Shell 1 recovered at 1.5",
        )
        show_state(w.info(), "trial_f3_shell1_recovered_1.5")
        w.select_tree_button("Part 1")
        inf_rec = wait_until(w.info, lambda i: is_settled(i) and any("mm3" in d for _, _, d in i["props"]), "Part 1 recovered volume")
        show_state(inf_rec, "trial_f3_part1_recovered_1.5")
        w.grab("trial_f3_recovered_1.5")

        # Undo via toolbar button "Undo" and poll frames for Item 7!
        w.press_button("Undo")
        undo_polls = []
        undo_distinct = []
        undo_building = 0
        for step in range(100):
            inf_u = w.info()
            snap = f"STATUS=[{' | '.join(inf_u['status'])}] TREE=[{' | '.join(d for _, _, d in inf_u['tree'])}] PROPS=[{' | '.join(d for _, _, d in inf_u['props'])}]"
            undo_polls.append((step, snap))
            if not undo_distinct or undo_distinct[-1] != snap:
                undo_distinct.append(snap)
            if not is_settled(inf_u):
                undo_building += 1
            elif "inner corners" in snap.lower():
                break
            time.sleep(0.03)
        print(f"Item 7 (Undo 1.5 -> 2.5): {len(undo_polls)} frames, {undo_building} while building, {len(undo_distinct)} distinct states:")
        for i, s in enumerate(undo_distinct):
            print(f"  undo state {i}: {s}")
        eroded_seen = any("37973" in s for _, s in undo_polls)
        print(f"Item 7 eroded volume (37973) seen during Undo: {eroded_seen}")
        show_state(w.info(), "trial_f3_after_undo_2.5")

        # Redo via toolbar button "Redo"
        w.press_button("Redo")
        inf_redo = wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" not in " ".join(i["status"] + [d for _, _, d in i["tree"]] + [d for _, _, d in i["props"]]).lower() and any("mm3" in d for _, _, d in i["props"]),
            "Redo recovered 1.5",
        )
        show_state(inf_redo, "trial_f3_after_redo_1.5")

    print("\n============================================================")
    print("ITEM 6B: Save ex2_f3_2.5mm on MAIN, open on TRIAL, Save again & diff")
    print("============================================================")
    main_saved = OUT / "win_f3_saved_by_main.solid"
    shutil.copy2(OUT / "ex2_f3_2.5mm_main.solid", main_saved)
    with open_window(MAIN_ROOT, main_saved, "main_f3_save") as w:
        wait_until(w.info, is_settled, "main f3 settled")
        w.select_tree_button("Part 1")
        inf_m = wait_until(w.info, lambda i: is_settled(i) and any("37973.150" in d for _, _, d in i["props"]), "main shows 37973.150")
        show_state(inf_m, "main_f3_2.5_part1")
        w.grab("main_f3_2.5")
        # Save on main (document has path!)
        w.press_button("Save")
        wait_until(w.info, lambda i: any("Saved" in s for s in i["status"]), "main saved")
        show_state(w.info(), "main_f3_2.5_after_save")

    trial_resaved = OUT / "win_f3_resaved_by_trial.solid"
    shutil.copy2(main_saved, trial_resaved)
    with open_window(TRIAL_ROOT, trial_resaved, "trial_reopen_main_saved") as w:
        inf_t = wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]]).lower(),
            "trial refuses main-saved f3",
        )
        show_state(inf_t, "trial_reopened_main_saved_initial")
        w.select_tree_button("Part 1")
        inf_tp = wait_until(w.info, is_settled, "trial reopened Part 1")
        show_state(inf_tp, "trial_reopened_main_saved_part1")
        # Save on trial (document has path!)
        w.press_button("Save")
        wait_until(w.info, lambda i: any("Saved" in s for s in i["status"]), "trial saved")
        show_state(w.info(), "trial_reopened_after_save")

    b_main = main_saved.read_text()
    b_trial = trial_resaved.read_text()
    if b_main == b_trial:
        print("FILE DIFF (saved_by_main vs resaved_by_trial): BYTE-FOR-BYTE IDENTICAL!")
    else:
        print(f"FILE DIFF: lengths main={len(b_main)}, trial={len(b_trial)}")
        dres = subprocess.run(["/usr/bin/diff", "-u", str(main_saved), str(trial_resaved)], text=True, capture_output=True)
        print(dres.stdout[:2000])

    print("\n============================================================")
    print("ITEM 6C: No thinner wall builds (f8_flush_1 on trial)")
    print("============================================================")
    f8_copy = OUT / "win_f8_flush_trial.solid"
    shutil.copy2(OUT / "win_no_thinner_f8_flush_trial.solid", f8_copy)
    with open_window(TRIAL_ROOT, f8_copy, "trial_f8_flush") as w:
        inf_f8 = wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]]).lower(),
            "trial refuses f8_flush_1",
        )
        show_state(inf_f8, "trial_f8_flush_initial")
        w.select_tree_button("Shell 1")
        inf_f8s = wait_until(w.info, is_settled, "f8_flush Shell 1 selected")
        show_state(inf_f8s, "trial_f8_flush_shell1")
        # Try typing 0.05 mm
        wall_field = next(((nid, val) for nid, _, val, _ in inf_f8s["fields"] if val.strip() in ("1", "1.0", "1.00", "1.000")), None)
        assert wall_field is not None, f"Wall field not found in {inf_f8s['fields']}"
        wid, wval = wall_field
        w.rc("ui", "type", f"node={wid}", "t=0.05", "from=0", f"to={len(wval)}")
        got_val = next((v for nid, _, v, _ in w.info()["fields"] if nid == wid), "")
        print(f"f8_flush thickness read-back before Return: {got_val!r}")
        assert got_val.strip() == "0.05"
        w.rc("key", "c=ReturnKey", "wait=1")
        inf_f8_005 = wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]] + [d for _, _, d in i["props"]]).lower(),
            "f8_flush still refused at 0.05",
        )
        show_state(inf_f8_005, "trial_f8_flush_at_0.05")

if __name__ == "__main__":
    run_all()
