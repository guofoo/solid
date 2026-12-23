#!/usr/bin/env python3
"""
Review DT — Items 6B, 6C, and extra Item 7 (Wedge) on hidden windows.
Never uses kill/pkill/timeout; stops every window only with solid-remote <pid> quit.
"""
import contextlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path
import sys
sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt")
from run_windows import OUT, TRIAL_ROOT, MAIN_ROOT, open_window, ui_info, wait_until, show_state, is_settled

def run_rest():
    print("============================================================")
    print("ITEM 6B: Save ex2_f3_2.5mm on MAIN, open on TRIAL, Save again & diff")
    print("============================================================")
    main_saved = OUT / "win_f3_saved_by_main.solid"
    shutil.copy2(OUT / "ex2_f3_2.5mm_main.solid", main_saved)
    with open_window(MAIN_ROOT, main_saved, "main_f3_save2") as w:
        wait_until(w.info, is_settled, "main f3 settled")
        w.select_tree_button("Part 1")
        inf_m = wait_until(w.info, lambda i: is_settled(i) and any("37973.15" in d for _, _, d in i["props"]), "main shows 37973.15")
        show_state(inf_m, "main_f3_2.5_part1")
        w.grab("main_f3_2.5")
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

    print("\n============================================================")
    print("ITEM 7 EXTRA: Trial window on ex3a_wedge_one_4.05 (exact-attempted Shell)")
    print("============================================================")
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
            snap = f"STATUS=[{' | '.join(inf['status'])}] TREE=[{' | '.join(d for _, _, d in inf['tree'])}] PROPS=[{' | '.join(d for _, _, d in inf['props'])}]"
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
        print(f"Item 7 (wedge_one_4.05 open): {len(polls)} polls, {building_frames} while building, {len(distinct)} distinct states:")
        for i, s in enumerate(distinct):
            print(f"  wedge state {i}: {s}")
        w.grab("item7_wedge_refused")

if __name__ == "__main__":
    run_rest()
