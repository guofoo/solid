"""Round 3 Item 4 (+ 2b Diameter check): One step to the side in hidden windows on HEAD (0e1c23ac)."""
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


def run():
    res = {}

    # 2b-Diameter: 64-circle sketch, Diameter (param2="16") emptied + Return + "25" typed while worker solves
    part64 = os.path.join(ROOT, "sketch64.solid")
    with HiddenWin("r3_i2b_64circles_diameter", part64) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Edit Sketch")
        w.wait_for("Line")
        _, ns = w.ui()
        vp = [n for n in ns if (n.get("path") or "").endswith(".viewport")][0]
        vx, vy, vw, vh = vp["bounds"]
        for fx in [0.55, 0.60, 0.58, 0.52, 0.62, 0.65, 0.50]:
            for fy in [0.40, 0.45, 0.35, 0.50, 0.30, 0.55]:
                w.click(vx + vw * fx, vy + vh * fy)
                if "param2" in w.snapshot()["fields"]:
                    break
            if "param2" in w.snapshot()["fields"]:
                break
        s0 = w.snapshot()
        w.click_fld("param2")
        w.key("KeyA", cmd=True)
        w.key("Backspace")
        w.rc("key", "c=ReturnKey")
        w.rc("text", "t=25", "wait=1")
        w.wait_for("Solving sketch", gone=True)
        s_after = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        res["2b_64circles_diameter"] = {"before": s0, "after_25": s_after, "after_bs": s_bs}

    # 4b: Untested texts (empty, spaces only, out of range, very long text, second refusal straight after first)
    with HiddenWin("r3_i4b_untested_texts", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        cases = {}
        for lbl, txt in [
            ("empty", ""),
            ("spaces", "   "),
            ("zero", "0"),
            ("neg_huge", "-999999"),
            ("very_long", "x" * 200),
            ("second_refusal", "stillbad"),
        ]:
            if lbl != "second_refusal":
                w.click_fld("param0")
                w.key("KeyA", cmd=True)
            if txt == "":
                w.key("Backspace")
            else:
                w.text(txt)
            w.key("ReturnKey")
            s_ret = w.snapshot()
            w.key("Backspace")
            s_bs = w.snapshot()
            # Re-enter "70" if not chaining straight into second_refusal
            if lbl != "very_long":
                w.text("70")
                w.key("ReturnKey")
                w.wait_for("Building", gone=True)
            else:
                # For very_long -> second_refusal, refuse again straight after first without clicking away!
                w.text("bad1")
                w.key("ReturnKey")
            cases[lbl] = {
                "ret_focus": s_ret["focus"], "ret_p0": s_ret["fields"].get("param0"), "ret_bar": s_ret["bar"],
                "bs_focus": s_bs["focus"], "bs_p0": s_bs["fields"].get("param0"), "bs_rows": s_bs["rows"],
            }
        # Also test spaces-only in name, and count 201 on Circular Pattern
        w.click_fld("name")
        w.key("KeyA", cmd=True)
        w.text("   ")
        w.key("ReturnKey")
        s_name_sp = w.snapshot()
        w.key("Backspace")
        s_name_bs = w.snapshot()
        cases["name_spaces"] = {
            "ret_focus": s_name_sp["focus"], "ret_name": s_name_sp["fields"].get("name"), "ret_bar": s_name_sp["bar"],
            "bs_focus": s_name_bs["focus"], "bs_name": s_name_bs["fields"].get("name"), "bs_rows": s_name_bs["rows"],
        }
        res["4b_untested_texts"] = cases

    with HiddenWin("r3_i4b_count_201_and_long", os.path.join(CX_FX, "angle.solid")) as w:
        w.wait_for("Circular Pattern 1")
        w.wait_for("Building", gone=True)
        w.click_row("Circular Pattern 1")
        w.click_fld("param5")
        w.key("KeyA", cmd=True)
        w.text("201")
        w.key("ReturnKey")
        s_201 = w.snapshot()
        w.key("Backspace")
        s_201_bs = w.snapshot()
        # Second refusal straight after first: type "0" -> Return
        w.text("0")
        w.key("ReturnKey")
        s_0 = w.snapshot()
        w.key("Delete")
        s_0_del = w.snapshot()
        res["4b_circ_count_201_and_second"] = {
            "201_ret": {"focus": s_201["focus"], "p5": s_201["fields"].get("param5"), "bar": s_201["bar"]},
            "201_bs": {"focus": s_201_bs["focus"], "p5": s_201_bs["fields"].get("param5"), "rows": s_201_bs["rows"]},
            "0_ret": {"focus": s_0["focus"], "p5": s_0["fields"].get("param5"), "bar": s_0["bar"]},
            "0_del": {"focus": s_0_del["focus"], "p5": s_0_del["fields"].get("param5"), "rows": s_0_del["rows"]},
        }

    # 4d: Properties panel wrapping in a narrow window (propswrap1 is in the tree!)
    with HiddenWin("r3_i4d_narrow_wrap", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.rc("window", "k=resize", "width=720", "height=700", "wait=1")
        w.click_fld("param0")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        s_ret1 = w.snapshot()
        # Type "85" directly WITHOUT Cmd+A to prove "70" stayed selected whole!
        w.text("85")
        s_typed = w.snapshot()
        w.key("ReturnKey")
        w.wait_for("Building", gone=True)
        s_applied = w.snapshot()
        # Even narrower: 580x650 -> refuse "-5" -> Backspace clears "85" -> "" in one keypress!
        w.rc("window", "k=resize", "width=580", "height=650", "wait=1")
        w.click_fld("param0")
        w.key("KeyA", cmd=True)
        w.text("-5")
        w.key("ReturnKey")
        s_ret2 = w.snapshot()
        w.key("Backspace")
        s_bs2 = w.snapshot()
        res["4d_narrow_wrap"] = {
            "w720_ret": {"focus": s_ret1["focus"], "p0": s_ret1["fields"].get("param0"), "bar": s_ret1["bar"]},
            "w720_typed_85": {"focus": s_typed["focus"], "p0": s_typed["fields"].get("param0")},
            "w720_applied": {"p0": s_applied["fields"].get("param0"), "bar": s_applied["bar"]},
            "w580_ret": {"focus": s_ret2["focus"], "p0": s_ret2["fields"].get("param0"), "bar": s_ret2["bar"]},
            "w580_bs": {"focus": s_bs2["focus"], "p0": s_bs2["fields"].get("param0"), "rows": s_bs2["rows"]},
        }

    # 4e-1: Escape after refusal (param0, driving_value, section_offset, sketch_size, conflict_name)
    with HiddenWin("r3_i4e_escape_after_refusal", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_fld("param0")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        w.key("Escape")
        s_p0_esc = w.snapshot()
        # section_offset
        w.click_btn("Section")
        w.click_fld("section_offset")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        w.key("Escape")
        s_so_esc = w.snapshot()
        # driving_value
        w.click_row("Box 1", dbl=True)
        st = json.loads(w.rc("status"))
        ww, wh = st["w"][0]["sz"]
        for fy in [0.5625, 0.435, 0.44, 0.43, 0.45]:
            w.click(ww * 0.50, wh * fy)
            if "driving_value" in w.snapshot()["fields"]:
                break
            w.click_row("Box 1", dbl=True)
        w.text("abc")
        w.key("ReturnKey")
        w.key("Escape")
        s_dv_esc = w.snapshot()
        res["4e_escape_after_refusal"] = {
            "param0_esc": {"focus": s_p0_esc["focus"], "p0": s_p0_esc["fields"].get("param0"), "rows": s_p0_esc["rows"], "bar": s_p0_esc["bar"]},
            "section_offset_esc": {"focus": s_so_esc["focus"], "so": s_so_esc["fields"].get("section_offset"), "rows": s_so_esc["rows"]},
            "driving_esc": {"focus": s_dv_esc["focus"], "dv": s_dv_esc["fields"].get("driving_value"), "rows": s_dv_esc["rows"]},
        }

    # 4e-2: Undo and Redo with keys in a refused field (param0, sketch_size, conflict_name)
    with HiddenWin("r3_i4e_undo_redo_refused", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        # param0: "abc" refused -> "70" selected -> Cmd+Z must NOT undo Box 1 width to 60!
        w.click_fld("param0")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        w.key("KeyZ", cmd=True)
        s_p0_z = w.snapshot()
        w.key("KeyZ", cmd=True, shift=True)
        s_p0_sz = w.snapshot()
        # conflict_name: type "good.solid", then "taken.solid" -> Return -> Cmd+Z brings back "good.solid", Cmd+Shift+Z brings back "taken.solid"
        setup_conflict(w)
        shutil.copyfile(os.path.join(CX_FX, "cd2-box.solid"), os.path.join(os.path.dirname(w.part_path), "taken.solid"))
        w.text("good.solid")
        w.key("KeyA", cmd=True)
        w.text("taken.solid")
        w.key("ReturnKey")
        s_cn_ref = w.snapshot()
        w.key("KeyZ", cmd=True)
        s_cn_z = w.snapshot()
        w.key("KeyZ", cmd=True, shift=True)
        s_cn_sz = w.snapshot()
        res["4e_undo_redo_refused"] = {
            "param0_z": {"focus": s_p0_z["focus"], "p0": s_p0_z["fields"].get("param0"), "bar": s_p0_z["bar"]},
            "param0_sz": {"focus": s_p0_sz["focus"], "p0": s_p0_sz["fields"].get("param0")},
            "conflict_ref": {"focus": s_cn_ref["focus"], "cn": s_cn_ref["fields"].get("conflict_name"), "bar": s_cn_ref["bar"]},
            "conflict_z": {"focus": s_cn_z["focus"], "cn": s_cn_z["fields"].get("conflict_name")},
            "conflict_sz": {"focus": s_cn_sz["focus"], "cn": s_cn_sz["fields"].get("conflict_name")},
        }

    with HiddenWin("r3_i4e_undo_redo_sketch_size", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Edit Sketch")
        w.wait_for("Line")
        w.click_btn("Line")
        w.click(600, 400)
        w.click_fld("sketch_size")
        w.text("7")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        s_ref = w.snapshot()
        w.key("KeyZ", cmd=True)
        s_z = w.snapshot()
        w.key("KeyZ", cmd=True, shift=True)
        s_sz = w.snapshot()
        w.key("Escape")
        s_esc = w.snapshot()
        res["4e_sketch_size_undo_redo_esc"] = {
            "ref": {"focus": s_ref["focus"], "sz": s_ref["fields"].get("sketch_size"), "bar": s_ref["bar"]},
            "z": {"focus": s_z["focus"], "sz": s_z["fields"].get("sketch_size")},
            "sz": {"focus": s_sz["focus"], "sz": s_sz["fields"].get("sketch_size")},
            "esc": {"focus": s_esc["focus"], "sz": s_esc["fields"].get("sketch_size"), "bar": s_esc["bar"]},
        }

    # 4e-3: Refusal while a choice list of the same form is open + name refused because another row has it
    with HiddenWin("r3_i4e_choice_list_refusal_and_dup_name", os.path.join(CX_FX, "angle.solid")) as w:
        w.wait_for("Circular Pattern 1")
        w.wait_for("Building", gone=True)
        w.click_row("Circular Pattern 1")
        # Open param0 choice list, type "abc" while list is open, press Return
        w.click_fld("param0")
        s_open = w.snapshot()
        w.key("KeyA", cmd=True)
        w.text("abc")
        s_typed = w.snapshot()
        w.key("ReturnKey")
        s_ret = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        # Restore valid axis Y, then test duplicate name ("Box 1") on Circular Pattern 1
        w.text("Y")
        w.key("ReturnKey")
        w.click_fld("name")
        w.key("KeyA", cmd=True)
        w.text("Box 1")
        w.key("ReturnKey")
        s_dup_ret = w.snapshot()
        w.key("Backspace")
        s_dup_bs = w.snapshot()
        res["4e_choice_refusal_and_dup_name"] = {
            "open": {"focus": s_open["focus"], "menus": s_open["menus"]},
            "typed": {"focus": s_typed["focus"], "menus": s_typed["menus"], "p0": s_typed["fields"].get("param0")},
            "ret": {"focus": s_ret["focus"], "menus": s_ret["menus"], "p0": s_ret["fields"].get("param0"), "bar": s_ret["bar"]},
            "bs": {"focus": s_bs["focus"], "p0": s_bs["fields"].get("param0"), "rows": s_bs["rows"]},
            "dup_ret": {"focus": s_dup_ret["focus"], "name": s_dup_ret["fields"].get("name"), "bar": s_dup_ret["bar"]},
            "dup_bs": {"focus": s_dup_bs["focus"], "name": s_dup_bs["fields"].get("name"), "rows": s_dup_bs["rows"]},
        }

    # Bonus: section_plane clicked twice (check what dismiss_tree_menu change does to R07!)
    with HiddenWin("r3_i4e_choice_click_twice", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_btn("Section")
        w.click_fld("section_plane")
        s1 = w.snapshot()
        w.click_fld("section_plane")
        s2 = w.snapshot()
        # Type "abc" while list is open and press Return
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        s3 = w.snapshot()
        w.key("Backspace")
        s4 = w.snapshot()
        res["4e_section_plane_click2_and_refusal"] = {
            "click1": {"focus": s1["focus"], "menus": s1["menus"]},
            "click2": {"focus": s2["focus"], "menus": s2["menus"]},
            "ref_ret": {"focus": s3["focus"], "menus": s3["menus"], "sp": s3["fields"].get("section_plane"), "bar": s3["bar"]},
            "ref_bs": {"focus": s4["focus"], "sp": s4["fields"].get("section_plane"), "rows": s4["rows"]},
        }

    # 4f: Engineer's four smaller things (item 1d)
    # 1d-1 & 1d-2: Existing Row's Direction takes typing & Apply ignores it; choice list open + click Apply Row only closes list
    with HiddenWin("r3_i4f_row_1d", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Edit Sketch")
        w.wait_for("Sketch Row")
        w.click(554, 620)
        w.click_btn("Sketch Row")
        # 1d-2: Open copy_direction list, click Apply Row -> only closes list!
        w.click_fld("copy_direction")
        s_list_open = w.snapshot()
        w.click_btn("Apply Row")
        s_apply1 = w.snapshot()
        w.click_btn("Apply Row")
        s_apply2 = w.snapshot()
        # 1d-1: Re-pick the existing Row circle -> type "Q" in copy_direction -> click Apply Row
        w.click(554, 620)
        s_repick = w.snapshot()
        if "copy_direction" in s_repick["fields"]:
            w.click_fld("copy_direction")
            w.key("KeyA", cmd=True)
            w.text("Q")
            w.click_btn("Apply Row")
            s_edit_apply = w.snapshot()
        else:
            s_edit_apply = {"note": "copy_direction not shown on repick"}
        res["4f_row_1d_1_and_2"] = {
            "list_open": {"focus": s_list_open["focus"], "menus": s_list_open["menus"]},
            "apply_clk1": {"focus": s_apply1["focus"], "menus": s_apply1["menus"], "bar": s_apply1["bar"]},
            "apply_clk2": {"focus": s_apply2["focus"], "menus": s_apply2["menus"], "bar": s_apply2["bar"]},
            "repick": {"flds": {k: v for k, v in s_repick["fields"].items() if k.startswith("copy_")}, "bar": s_repick["bar"]},
            "edit_apply": s_edit_apply if "note" in s_edit_apply else {"focus": s_edit_apply["focus"], "bar": s_edit_apply["bar"], "dir": s_edit_apply["fields"].get("copy_direction")},
        }

    # 1d-3 & 1d-4: Revolve list -> space menu Fit -> (a) press Revolve again + choose Line 1; (b) press Delete + Cmd+Z
    with HiddenWin("r3_i4f_revolve_space_1d3", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Revolve")
        s0 = w.snapshot()
        # First right-click in empty space closes Revolve list; second opens Space menu
        w.rc("mouse", "k=click", "x=600", "y=400", "b=1", "wait=1")
        s_rc1 = w.snapshot()
        w.rc("mouse", "k=click", "x=600", "y=400", "b=1", "wait=1")
        s_rc2 = w.snapshot()
        if not s_rc2["menus"]:
            w.rc("mouse", "k=click", "x=600", "y=400", "b=2", "wait=1")
            s_rc2 = w.snapshot()
        w.click_btn("Fit")
        s_fit = w.snapshot()
        w.click_btn("Revolve")
        s_rev2 = w.snapshot()
        if "Line 1" in s_rev2["menus"]:
            w.click_btn("Line 1")
            w.wait_for("Building", gone=True)
        s_created = w.snapshot()
        res["4f_revolve_space_1d3"] = {
            "open": {"menus": s0["menus"]},
            "rc1": {"menus": s_rc1["menus"]},
            "rc2": {"menus": s_rc2["menus"]},
            "fit": {"menus": s_fit["menus"], "bar": s_fit["bar"]},
            "rev2": {"menus": s_rev2["menus"], "bar": s_rev2["bar"]},
            "created": {"rows": s_created["rows"], "bar": s_created["bar"]},
        }

    with HiddenWin("r3_i4f_revolve_space_1d4", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Revolve")
        w.rc("mouse", "k=click", "x=600", "y=400", "b=1", "wait=1")
        w.rc("mouse", "k=click", "x=600", "y=400", "b=1", "wait=1")
        if not w.snapshot()["menus"]:
            w.rc("mouse", "k=click", "x=600", "y=400", "b=2", "wait=1")
        w.click_btn("Fit")
        s_fit = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        w.key("KeyZ", cmd=True)
        w.wait_for("Building", gone=True)
        s_undo = w.snapshot()
        res["4f_revolve_space_1d4"] = {
            "fit": {"menus": s_fit["menus"], "bar": s_fit["bar"]},
            "del": {"rows": s_del["rows"], "bar": s_del["bar"]},
            "undo": {"rows": s_undo["rows"], "bar": s_undo["bar"]},
        }

    out = os.path.join(ROOT, "r3_item4.json")
    with open(out, "w") as f:
        json.dump(res, f, indent=2)
    print(f"Wrote {out}")
    for k, v in res.items():
        print(f"\n=== {k} ===")
        print(json.dumps(v, indent=2)[:1800])


if __name__ == "__main__":
    run()
