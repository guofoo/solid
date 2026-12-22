"""Round 3 Item 2: Verify the three moved tests in real hidden windows on 0e1c23ac."""
import json
import os
import sys

sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc")
import winlib
winlib.WINLOG = os.path.join(winlib.ROOT, "windows_r3.log")
from winlib import HiddenWin, ROOT, CX_FX


def make_64_circle_part(path):
    """Build a valid .solid file matching Form::AskLarge: 1 big constrained circle (center [15,10], r=8, Diameter 16) + 64 small circles."""
    points = [{"id": 1, "at": [15.0, 10.0]}]
    curves = [{"id": 1, "number": 1, "type": "circle", "center": 1, "radius": 8.0}]
    outlines = [{"id": 1, "curves": [1]}]
    pid = 2
    cid = 2
    oid = 2
    for i in range(64):
        x = -40.0 + 3.0 * (i % 8)
        y = -40.0 + 3.0 * (i // 8)
        points.append({"id": pid, "at": [x, y]})
        curves.append({"id": cid, "number": cid, "type": "circle", "center": pid, "radius": 0.5})
        outlines.append({"id": oid, "curves": [cid]})
        pid += 1
        cid += 1
        oid += 1
    doc = {
        "format": "solid-document",
        "version": 26,
        "units": "mm",
        "next_id": 2,
        "items": [
            {
                "id": 1,
                "name": "Sketch 1",
                "sketch": {
                    "plane": "xy",
                    "next_ids": [pid, cid, 2],
                    "points": points,
                    "curves": curves,
                    "constraints": [{"id": 1, "number": 1, "type": "diameter", "curve": 1, "value": 16.0}],
                    "outlines": outlines,
                },
                "position": [0.0, 0.0, 0.0],
                "rotation": [0.0, 0.0, 0.0],
                "color": [138, 160, 186],
                "visible": True,
            }
        ],
    }
    with open(path, "w") as f:
        json.dump(doc, f, indent=2)


def run():
    res = {}

    # 2a: Revolve with its axis list open, left by exits that end Revolve, then Delete
    # 2a-1: Revolve list open -> Escape (ends Revolve + closes list) -> Delete (deletes Sketch 1, Undo restores)
    with HiddenWin("r3_i2a_revolve_esc_del", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Revolve")
        s_open = w.snapshot()
        w.key("Delete")
        s_del_open = w.snapshot()
        w.key("Escape")
        s_esc = w.snapshot()
        w.key("Delete")
        s_del_after = w.snapshot()
        w.key("KeyZ", cmd=True)
        w.wait_for("Building", gone=True)
        s_undo = w.snapshot()
        res["2a_revolve_esc_del"] = {
            "open": s_open, "del_while_open": s_del_open, "after_esc": s_esc,
            "del_after_esc": s_del_after, "after_undo": s_undo,
        }

    # 2a-2: Revolve list open -> click Box (1st closes list, 2nd adds Box 1 ending Revolve) -> Delete (deletes Box 1, Undo restores)
    with HiddenWin("r3_i2a_revolve_box_del", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Revolve")
        s_open = w.snapshot()
        w.click_btn("Box")  # closes list
        s_clk1 = w.snapshot()
        w.click_btn("Box")  # adds Box 1, ending Revolve
        w.wait_for("Box 1")
        w.wait_for("Building", gone=True)
        s_clk2 = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        w.key("KeyZ", cmd=True)
        w.wait_for("Building", gone=True)
        s_undo = w.snapshot()
        res["2a_revolve_box_del"] = {
            "open": s_open, "clk1": s_clk1, "clk2": s_clk2, "del": s_del, "undo": s_undo,
        }

    # 2a-3: Revolve list open -> click Undo toolbar (after renaming Sketch 1 -> Sketch A) -> Delete
    with HiddenWin("r3_i2a_revolve_undo_del", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_fld("name")
        w.key("KeyA", cmd=True)
        w.text("Sketch A")
        w.key("ReturnKey")
        w.click_row("Sketch A")
        w.click_btn("Revolve")
        s_open = w.snapshot()
        w.click_btn("Undo")  # closes list
        s_u1 = w.snapshot()
        w.click_btn("Undo")  # undoes rename, ends Revolve
        s_u2 = w.snapshot()
        w.key("Delete")
        s_del = w.snapshot()
        w.key("KeyZ", cmd=True)
        w.wait_for("Building", gone=True)
        s_undo = w.snapshot()
        res["2a_revolve_undo_del"] = {
            "open": s_open, "u1": s_u1, "u2": s_u2, "del": s_del, "undo": s_undo,
        }

    # 2b: Sketch of 64 circles: Diameter emptied + Return, with keys typed while worker has it
    part64 = os.path.join(ROOT, "sketch64.solid")
    make_64_circle_part(part64)
    with HiddenWin("r3_i2b_64circles_worker_refusal", part64) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Edit Sketch")
        w.wait_for("Line")
        # Select the big circle at [15, 10] r=8 -> in viewport let's find it or click near center-right
        # First check viewport bounds and click around the circle outline or check if clicking the Diameter label selects it
        _, ns = w.ui()
        vp = [n for n in ns if (n.get("path") or "").endswith(".viewport")][0]
        vx, vy, vw, vh = vp["bounds"]
        # Scan a small grid around the right/upper half to hit Circle 1 (center [15, 10], r=8)
        picked = False
        for fx in [0.55, 0.60, 0.58, 0.52, 0.62, 0.65, 0.50, 0.48]:
            for fy in [0.40, 0.45, 0.35, 0.50, 0.30, 0.55]:
                w.click(vx + vw * fx, vy + vh * fy)
                s = w.snapshot()
                if "param0" in s["fields"] and s["fields"]["param0"] in ("16", "15", "8"):
                    picked = True
                    break
            if picked:
                break
        s_picked = w.snapshot()
        if not picked:
            # Try Fit first, then click Circle 1 or inspect what's in fields
            w.key("KeyF")
            for fx in [0.70, 0.75, 0.80, 0.65, 0.60, 0.85, 0.55]:
                for fy in [0.25, 0.30, 0.35, 0.20, 0.40, 0.45]:
                    w.click(vx + vw * fx, vy + vh * fy)
                    s = w.snapshot()
                    if "param0" in s["fields"] and ("Diameter" in s["bar"] or "Circle 1" in s["bar"]):
                        picked = True
                        break
                if picked:
                    break
            s_picked = w.snapshot()
        # Now if Circle 1 is picked, param0 is Diameter (or let's check all fields/labels!)
        # Actually click the Diameter constraint row if shown, or param0 of Circle 1!
        s_before_edit = w.snapshot()
        if "param0" in s_before_edit["fields"]:
            w.click_fld("param0")
            w.key("KeyA", cmd=True)
            w.key("Backspace")
            # Send Return WITHOUT wait=1 so we can type keys while the worker is solving!
            w.rc("key", "c=ReturnKey")
            # Type "25" immediately while worker may be solving!
            w.rc("text", "t=25", "wait=1")
            w.wait_for("Solving sketch", gone=True)
            s_after = w.snapshot()
            # Also try a Backspace to verify focus stayed on param0 and edits field, not sketch
            w.key("Backspace")
            s_bs = w.snapshot()
            res["2b_64circles"] = {
                "picked": picked, "before_edit": s_before_edit,
                "after_ret_and_25": s_after, "after_bs": s_bs,
            }
        else:
            res["2b_64circles"] = {"picked": picked, "before_edit": s_before_edit}

    # 2c: After an answered ask, Size 40 and Return with no first point -> keys stay on Size and it shows 40
    with HiddenWin("r3_i2c_answered_ask_size_40", os.path.join(CX_FX, "cd2-AtOnce.solid")) as w:
        w.wait_for("Sketch 1")
        w.wait_for("Building", gone=True)
        w.click_row("Sketch 1")
        w.click_btn("Edit Sketch")
        w.wait_for("Dimension")
        w.click_btn("Dimension")
        # Click Circle 1 outline at (554, 620) to place Diameter dimension -> opens ask on param0!
        w.click(554, 620)
        s_ask1 = w.snapshot()
        if "param0" not in s_ask1["fields"]:
            # Place label with second click nearby
            w.click(590, 590)
            s_ask1 = w.snapshot()
        # Type "24" and press Return to answer the ask!
        w.text("24")
        w.key("ReturnKey")
        w.wait_for("Solving sketch", gone=True)
        s_answered = w.snapshot()
        # Switch to Line tool (no first point!)
        w.click_btn("Line")
        # Type 40 in sketch_size and press Return
        w.click_fld("sketch_size")
        w.key("KeyA", cmd=True)
        w.text("40")
        w.key("ReturnKey")
        s_size40 = w.snapshot()
        # Verify Backspace edits sketch_size ("40" -> "4") and does not touch Sketch 1
        w.key("Backspace")
        s_bs = w.snapshot()
        res["2c_answered_ask_size_40"] = {
            "ask1": s_ask1, "answered": s_answered, "size40_ret": s_size40, "after_bs": s_bs,
        }

    out = os.path.join(ROOT, "r3_item2.json")
    with open(out, "w") as f:
        json.dump(res, f, indent=2)
    print(f"Wrote {out}")
    for k, v in res.items():
        print(f"=== {k} ===")
        for sk, sv in v.items():
            if isinstance(sv, dict) and "focus" in sv:
                flds = {fk: fv for fk, fv in sv["fields"].items() if fk in ("param0", "param1", "param2", "sketch_size", "name")}
                print(f"  {sk:18s}: focus={sv['focus']!r} menus={sv['menus']} rows={sv['rows']} flds={flds} bar={sv['bar']!r}")
            else:
                print(f"  {sk:18s}: {sv}")


if __name__ == "__main__":
    run()
