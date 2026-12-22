"""Item 4 Tab comparison: Tab from the last field of forms (refused vs unchanged), runnable on HEAD and on tree before (ee569082)."""
import json
import os
import shutil
import sys

sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc")
import winlib
winlib.WINLOG = os.path.join(winlib.ROOT, "windows_r3.log")
from winlib import HiddenWin, ROOT, CX_FX


def edit_box_width_70(w):
    w.wait_for("Box 1")
    w.wait_for("Building", gone=True)
    w.click_row("Box 1")
    w.click_fld("param0")
    w.key("KeyA", cmd=True)
    w.text("70")
    w.key("ReturnKey")
    w.wait_for("Building", gone=True)


def setup_conflict(w):
    edit_box_width_70(w)
    shutil.copyfile(os.path.join(CX_FX, "angle.solid"), w.part_path)
    w.key("KeyS", cmd=True)
    w.wait_for("Save Under Another Name")
    w.click_btn("Save Under Another Name")


def run_pair(tag, name, part, setup_fn, fld, bad_text):
    out = {}
    for kind, do_bad in [("unchanged", False), ("refused", True)]:
        with HiddenWin(f"r3_tab_{tag}_{name}_{kind}", os.path.join(CX_FX, part)) as w:
            setup_fn(w)
            w.click_fld(fld)
            if do_bad:
                w.key("KeyA", cmd=True)
                if bad_text == "":
                    w.key("Backspace")
                else:
                    w.text(bad_text)
            s_before = w.snapshot()
            w.key("Tab")
            s_tab = w.snapshot()
            w.key("Backspace")
            s_bs = w.snapshot()
            w.key("KeyZ", cmd=True)
            w.wait_for("Building", gone=True)
            s_undo = w.snapshot()
            out[kind] = {
                "before_rows": s_before["rows"],
                "tab_focus": s_tab["focus"],
                "tab_bar": s_tab["bar"],
                "tab_rows": s_tab["rows"],
                "bs_rows": s_bs["rows"],
                "bs_bar": s_bs["bar"],
                "bs_deleted_doc": s_bs["rows"] != s_tab["rows"],
                "undo_rows": s_undo["rows"],
                "undo_restored": s_undo["rows"] == s_before["rows"],
            }
    return out


def setup_box(w):
    edit_box_width_70(w)
    for _ in range(10):
        if "density" in w.snapshot()["fields"]:
            break
        w.rc("mouse", "k=scroll", "x=1150", "y=400", "dy=200", "wait=1")


def setup_section(w):
    edit_box_width_70(w)
    w.click_btn("Section")


def setup_circ(w):
    w.wait_for("Circular Pattern 1")
    w.wait_for("Building", gone=True)
    w.click_row("Circular Pattern 1")


def setup_sketch_row(w):
    w.wait_for("Sketch 1")
    w.wait_for("Building", gone=True)
    w.click_row("Sketch 1")
    w.click_btn("Edit Sketch")
    w.wait_for("Sketch Row")
    w.click(554, 620)
    w.click_btn("Sketch Row")


def setup_sketch_size(w):
    w.wait_for("Sketch 1")
    w.wait_for("Building", gone=True)
    w.click_row("Sketch 1")
    w.click_btn("Edit Sketch")
    w.wait_for("Line")
    w.click_btn("Line")


def setup_fillet_form(w):
    w.wait_for("Box 1")
    w.wait_for("Building", gone=True)
    w.click_btn("Fillet")
    w.wait_for("Apply")
    w.click_row("Box 1")


def main():
    tag = sys.argv[1] if len(sys.argv) > 1 else "head"
    cases = [
        ("density", "cd2-box.solid", setup_box, "density", "0"),
        ("section_offset", "cd2-box.solid", setup_section, "section_offset", "abc"),
        ("circ_param5", "angle.solid", setup_circ, "param5", "1"),
        ("conflict_name", "cd2-box.solid", setup_conflict, "conflict_name", ""),
        ("fillet_value", "cd2-box.solid", setup_fillet_form, "feature_pick_value", "abc"),
        ("sketch_size", "cd2-AtOnce.solid", setup_sketch_size, "sketch_size", "abc"),
        ("row_direction", "cd2-AtOnce.solid", setup_sketch_row, "copy_direction", "Q"),
    ]
    res = {}
    for name, part, fn, fld, bad in cases:
        res[name] = run_pair(tag, name, part, fn, fld, bad)
        u, r = res[name]["unchanged"], res[name]["refused"]
        print(f"{name:16s} | unch -> {u['tab_focus']!r} del={u['bs_deleted_doc']} | ref -> {r['tab_focus']!r} del={r['bs_deleted_doc']} undo_ok={r['undo_restored']} | ref_bar={r['tab_bar']!r}", flush=True)
    out = os.path.join(ROOT, f"r3_tab_{tag}.json")
    with open(out, "w") as f:
        json.dump(res, f, indent=2)
    print(f"Wrote {out}")


if __name__ == "__main__":
    main()
