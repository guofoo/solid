#!/usr/bin/env python3
"""Finish 6B-status-check, 6C (f8_flush_1), and Item 7 (wedge_one_4.05)."""
import json
import shutil
import subprocess
import time
from pathlib import Path
import sys
sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt")
from run_windows import OUT, TRIAL_ROOT, open_window, ui_info, wait_until, show_state, is_settled, get_nodes

def status_text(w):
    for n in get_nodes(w.ui_json()):
        if "status" in n.get("path", ""):
            return n.get("text") or n.get("name") or ""
    return ""

def run():
    # 1. Verify Save status on trial reopening main-saved file (make a fresh copy with older mtime to confirm disk write!)
    main_saved = OUT / "win_f3_saved_by_main.solid"
    trial_resaved = OUT / "win_f3_resaved_by_trial2.solid"
    shutil.copy2(main_saved, trial_resaved)
    with open_window(TRIAL_ROOT, trial_resaved, "trial_reopen_save_check") as w:
        wait_until(w.info, lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]]).lower(), "settled refused")
        print("BEFORE SAVE status:", repr(status_text(w)))
        w.press_button("Save")
        time.sleep(0.3)
        print("AFTER SAVE status: ", repr(status_text(w)))
    dres = subprocess.run(["/usr/bin/diff", "-u", str(main_saved), str(trial_resaved)], text=True, capture_output=True)
    print(f"DIFF (main_saved vs trial_resaved2): rc={dres.returncode}, stdout={dres.stdout!r}")

    # 2. Item 6C: f8_flush_1 (no thinner wall builds)
    f8_copy = OUT / "win_f8_flush_trial.solid"
    shutil.copy2(OUT / "win_no_thinner_f8_flush_trial.solid", f8_copy)
    with open_window(TRIAL_ROOT, f8_copy, "trial_f8_flush") as w:
        inf_f8 = wait_until(w.info, lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]]).lower(), "f8_flush refused")
        show_state(inf_f8, "trial_f8_flush_initial")
        print("f8_flush status:", repr(status_text(w)))
        w.select_tree_button("Shell 1")
        inf_f8s = wait_until(w.info, is_settled, "f8_flush Shell 1 selected")
        show_state(inf_f8s, "trial_f8_flush_shell1")
        wall_field = next(((nid, val) for nid, _, val, _ in inf_f8s["fields"] if val.strip() in ("1", "1.0", "1.00", "1.000")), None)
        assert wall_field is not None, f"Wall field not found in {inf_f8s['fields']}"
        wid, wval = wall_field
        w.rc("ui", "type", f"node={wid}", "t=0.05", "from=0", f"to={len(wval)}")
        got_val = next((v for nid, _, v, _ in w.info()["fields"] if nid == wid), "")
        print(f"f8_flush read-back before Return: {got_val!r}")
        assert got_val.strip() == "0.05"
        w.rc("key", "c=ReturnKey", "wait=1")
        inf_f8_005 = wait_until(
            w.info,
            lambda i: is_settled(i) and "inner corners" in " ".join(i["status"] + [d for _, _, d in i["tree"]] + [d for _, _, d in i["props"]]).lower(),
            "f8_flush still refused at 0.05",
        )
        show_state(inf_f8_005, "trial_f8_flush_at_0.05")
        print("f8_flush at 0.05 status:", repr(status_text(w)))

    # 3. Item 7 extra: ex3a_wedge_one_4.05 (exact kernel runs before falling back to refusal!)
    wedge_copy = OUT / "win_wedge_one_4.05_trial.solid"
    shutil.copy2(OUT / "ex3a_wedge_one_4.05_trial.solid", wedge_copy)
    with open_window(TRIAL_ROOT, wedge_copy, "trial_wedge_item7", wait_ready=False) as w:
        polls = []
        distinct = []
        building_frames = 0
        grabbed = False
        for step in range(150):
            r = w.remote_raw("ui", "json=1")
            if r.returncode != 0:
                time.sleep(0.02)
                continue
            inf = ui_info(json.loads(r.stdout))
            snap = f"STATUS=[{' | '.join(inf['status'])}] TREE=[{' | '.join(d for _, _, d in inf['tree'])}]"
            polls.append((step, snap))
            if not distinct or distinct[-1] != snap:
                distinct.append(snap)
            if not is_settled(inf):
                building_frames += 1
                if not grabbed:
                    w.grab("item7_wedge_building")
                    grabbed = True
            else:
                if "inner corners" in snap.lower():
                    break
            time.sleep(0.03)
        print(f"Item 7 (wedge_one_4.05): {len(polls)} polls, {building_frames} while building, {len(distinct)} distinct states:")
        for i, s in enumerate(distinct):
            print(f"  wedge state {i}: {s}")
        w.grab("item7_wedge_refused")
        w.select_tree_button("Part 1")
        show_state(wait_until(w.info, is_settled, "wedge Part 1"), "trial_wedge_part1")

if __name__ == "__main__":
    run()
