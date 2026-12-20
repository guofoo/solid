#!/usr/bin/env python3
"""Item 1: Replay seventh read's finding in hidden windows of trial and main (above & below, Undo, Redo, cold open)."""
import json
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).parent))
from winlib import open_window, REPORT_DIR, TRIAL_ROOT

SEVENTH = TRIAL_ROOT / "docs/notes/2026-12-19/review-bp-evidence-seventh"
UPPER_SRC = SEVENTH / "cause-head/before.solid.unchecked"
LOWER_SRC = SEVENTH / "repeat-low-head/before.solid.unchecked"


def run_direction(which, direction, src):
    results = {}
    label = f"item1_{direction}"
    with open_window(which, label, src) as w:
        # 1. Select Chamfer 1 standing
        w.press_tree_row("Chamfer 1")
        results["standing"] = w.extract_readings()

        # 2. Remove Mirror 1 alone (Remove Feature)
        w.press_tree_row("Mirror 1")
        w.press_button("Remove Feature")
        w.wait_settled("after Remove Feature")
        w.press_tree_row("Chamfer 1")
        results["mirror_removed"] = w.extract_readings()
        w.save_doc()
        results["gone_bytes"] = w.doc_path.read_bytes()

        # 3. Make Hole 1 fail (diameter 100)
        w.press_tree_row("Hole 1")
        w.type_field_by_path_suffix("param0", "100")
        w.wait_settled("after Hole diameter 100")

        # Select Chamfer 1
        w.press_tree_row("Chamfer 1")
        results["hole_failed"] = w.extract_readings()
        w.save_doc()
        failed_path = REPORT_DIR / "runs" / f"{label}_{which}_failed.solid.unchecked"
        failed_path.write_bytes(w.doc_path.read_bytes())
        results["failed_bytes"] = w.doc_path.read_bytes()

        # 4. Undo diameter edit
        w.undo()
        w.press_tree_row("Chamfer 1")
        results["after_undo"] = w.extract_readings()

        # 5. Redo diameter edit
        w.redo()
        w.press_tree_row("Chamfer 1")
        results["after_redo"] = w.extract_readings()

    # 6. Cold reopen of saved failed file (and also cross-open trial's saved file on main)
    with open_window(which, f"{label}_cold", failed_path) as w2:
        w2.press_tree_row("Chamfer 1")
        results["cold_open"] = w2.extract_readings()
        w2.save_doc()
        results["cold_resave_bytes"] = w2.doc_path.read_bytes()

    return results


def strip_volatile(readings):
    """Strip path-specific Save receipt filenames if needed while keeping all meaningful UI texts."""
    r = dict(readings)
    # Normalize status if it only mentions full path to part.solid
    return r


def main():
    all_ok = True
    summary = {}
    for direction, src in [("upper", UPPER_SRC), ("lower", LOWER_SRC)]:
        print(f"=== Item 1: {direction} ===")
        r_main = run_direction("main", direction, src)
        r_trial = run_direction("trial", direction, src)
        dir_summary = {}
        for stage in ("standing", "mirror_removed", "hole_failed", "after_undo", "after_redo", "cold_open"):
            m = strip_volatile(r_main[stage])
            t = strip_volatile(r_trial[stage])
            eq = (m == t)
            if not eq:
                all_ok = False
            dir_summary[stage] = {"equal": eq, "main": m, "trial": t}
            print(f"  [{direction}] {stage}: equal={eq}")
            print(f"    status        : {t['status']!r}")
            print(f"    selection_note: {t['selection_note']!r}")
            print(f"    build_state   : {t['build_state']!r}")
            print(f"    picked_lines  : {t['picked_lines']!r}")
            if not eq:
                for k in m:
                    if m[k] != t[k]:
                        print(f"    DIFF {k}:\n      MAIN : {m[k]!r}\n      TRIAL: {t[k]!r}")
        for bkey in ("gone_bytes", "failed_bytes", "cold_resave_bytes"):
            eq = (r_main[bkey] == r_trial[bkey])
            if not eq:
                all_ok = False
            dir_summary[bkey] = {"equal": eq, "main_len": len(r_main[bkey]), "trial_len": len(r_trial[bkey])}
            print(f"  [{direction}] {bkey}: equal={eq} (main={len(r_main[bkey])}B, trial={len(r_trial[bkey])}B)")
        summary[direction] = dir_summary
    out_file = REPORT_DIR / "item1_results.json"
    out_file.write_text(json.dumps(summary, indent=2))
    print("ITEM 1 ALL EQUAL:", all_ok)
    sys.exit(0 if all_ok else 1)


if __name__ == "__main__":
    main()
