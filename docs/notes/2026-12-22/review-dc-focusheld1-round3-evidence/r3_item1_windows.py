"""Round 3 Item 1: Replay our four Finding 2 windows + p3b_click_other_field on 0e1c23ac."""
import json
import os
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


def run():
    res = {}

    # 1. Box 1 Width (param0): "abc" -> Return -> BS, Del; and "-5" -> Return -> BS, Del
    with HiddenWin("r3_i1_param0_abc_neg", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_fld("param0")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        s_abc_ret = w.snapshot()
        w.key("Backspace")
        s_abc_bs = w.snapshot()
        # Type 70 back, then -5 -> Return -> Delete
        w.text("-5")
        w.key("ReturnKey")
        s_neg_ret = w.snapshot()
        w.key("Delete")
        s_neg_del = w.snapshot()
        res["param0_abc_neg"] = {
            "abc_ret": s_abc_ret, "abc_bs": s_abc_bs,
            "neg_ret": s_neg_ret, "neg_del": s_neg_del,
        }

    # 2. Driving value (Width label): "abc" -> Return -> BS, Del
    with HiddenWin("r3_i1_driving_abc", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_row("Box 1", dbl=True)
        st = json.loads(w.rc("status"))
        ww, wh = st["w"][0]["sz"]
        for fy in [0.5625, 0.435, 0.44, 0.43, 0.45, 0.42]:
            w.click(ww * 0.50, wh * fy)
            if "driving_value" in w.snapshot()["fields"]:
                break
            w.click_row("Box 1", dbl=True)
        s_open = w.snapshot()
        w.text("abc")
        w.key("ReturnKey")
        s_ret = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        # Type "abc" again -> Return -> Delete
        w.text("abc")
        w.key("ReturnKey")
        s_ret2 = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        res["driving_abc"] = {
            "open": s_open, "ret": s_ret, "bs": s_bs, "ret2": s_ret2, "del": s_del,
        }

    # 3. Circular Pattern Count (param5): "1" -> Return -> BS, Del
    with HiddenWin("r3_i1_circ_count1", os.path.join(CX_FX, "angle.solid")) as w:
        w.wait_for("Circular Pattern 1")
        w.wait_for("Building", gone=True)
        w.click_row("Circular Pattern 1")
        w.click_fld("param5")
        w.key("KeyA", cmd=True)
        w.text("1")
        w.key("ReturnKey")
        s_ret = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        w.text("1")
        w.key("ReturnKey")
        s_ret2 = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        res["circ_count1"] = {"ret": s_ret, "bs": s_bs, "ret2": s_ret2, "del": s_del}

    # 4. Section Offset (section_offset): "abc" -> Return -> BS, Del
    with HiddenWin("r3_i1_section_offset_abc", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_btn("Section")
        w.click_fld("section_offset")
        w.key("KeyA", cmd=True)
        w.text("abc")
        w.key("ReturnKey")
        s_ret = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        w.text("abc")
        w.key("ReturnKey")
        s_ret2 = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        res["section_offset_abc"] = {"ret": s_ret, "bs": s_bs, "ret2": s_ret2, "del": s_del}

    # 5. p3b_click_other_field: section_plane list open -> click section_offset -> BS, Del
    with HiddenWin("r3_i1_click_other_field", os.path.join(CX_FX, "cd2-box.solid")) as w:
        edit_box_width_70(w)
        w.click_btn("Section")
        w.click_fld("section_plane")
        s_open = w.snapshot()
        w.click_fld("section_offset")
        s_clk = w.snapshot()
        w.key("Backspace")
        s_bs = w.snapshot()
        w.text("12")
        w.key("ArrowLeft")
        w.key("Delete")
        s_del = w.snapshot()
        res["click_other_field"] = {"open": s_open, "clk": s_clk, "bs": s_bs, "del": s_del}

    out = os.path.join(ROOT, "r3_item1.json")
    with open(out, "w") as f:
        json.dump(res, f, indent=2)
    print(f"Wrote {out}")
    for k, v in res.items():
        print(f"=== {k} ===")
        for sk, sv in v.items():
            flds = {fk: fv for fk, fv in sv["fields"].items() if fk in ("param0", "param5", "driving_value", "section_plane", "section_offset")}
            print(f"  {sk:8s}: focus={sv['focus']!r} menus={sv['menus']} rows={sv['rows']} flds={flds} bar={sv['bar']!r}")


if __name__ == "__main__":
    run()
