#!/usr/bin/env python3
"""Fast exact-coordinate selection pick check for Item 3 + remaining notice kinds (Mirror, 1-off-part grid, removed_owners live check)."""
import json
import math
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).parent))
from winlib import open_window, REPORT_DIR

OUT_DIR = REPORT_DIR / "notice_docs"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_doc(name, items, version=34):
    path = OUT_DIR / f"{name}.solid.unchecked"
    doc = {
        "format": "solid-document",
        "version": version,
        "units": "mm",
        "next_id": max(i["id"] for i in items) + 1,
        "items": items,
    }
    path.write_text(json.dumps(doc, indent=2))
    return path


def item(i, name, pos=(0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.0), **extra):
    d = {
        "id": i,
        "name": name,
        "position": list(pos),
        "rotation": list(rot),
        "color": [150, 178, 146],
        "visible": True,
    }
    d.update(extra)
    return d


def click_world(w, view, bbox_center, bbox_size, target_world, want_substr):
    w.press_button("Select")
    w.press_button(view)
    w.press_button("Fit")
    w.wait_settled(f"after {view} Fit")
    cx, cy, cw, ch = w.canvas_bounds()
    diag = math.sqrt(sum(s * s for s in bbox_size))
    # Try exact Fit projection scale, with a tiny neighborhood around the rim
    scale = ch * math.cos(math.radians(16.0)) / (1.08 * diag)
    dx_w = target_world[0] - bbox_center[0]
    dy_w = target_world[1] - bbox_center[1]
    dz_w = target_world[2] - bbox_center[2]
    if view == "Top":
        a, b = dx_w, -dz_w
    elif view == "Front":
        a, b = dx_w, dy_w
    else:
        raise ValueError(view)
    base_x = cx + cw / 2.0 + a * scale
    base_y = cy + ch / 2.0 - b * scale
    # Try exact point first, then tiny 2px offsets in case of projection factor rounding
    for factor in (1.0, 0.92, 1.08, 0.85, 1.15):
        tx = cx + cw / 2.0 + a * scale * factor
        ty = cy + ch / 2.0 - b * scale * factor
        for ox, oy in ((0, 0), (-3, 0), (3, 0), (0, -3), (0, 3)):
            w.click_xy(tx + ox, ty + oy)
            w.wait_settled("after click")
            st = w.extract_readings()["status"]
            if want_substr in st:
                return st
    return w.extract_readings()["status"]


def main():
    all_ok = True
    results = {}

    # 1. Truly "lands off the part" 2x2 grid with ONLY ONE copy off the part:
    # Box 80x20x80 rotated 45° about Y (diamond |x|+|z| <= 40*sqrt(2) = 56.57).
    # Hole 1 at (-20, 20, -20) -> |-20|+|-20| = 40 <= 56.57 (IN)
    # Linear Grid X spacing 50 count 2, Z spacing 50 count 2:
    #   row 1 col 1: (-20, -20) -> |x|+|z|=40 <= 56.57 -> CUT
    #   row 1 col 2: (+30, -20) -> |x|+|z|=50 <= 56.57 -> CUT
    #   row 2 col 1: (-20, +30) -> |x|+|z|=50 <= 56.57 -> CUT
    #   row 2 col 2: (+30, +30) -> |x|+|z|=60 > 56.57 -> OFF THE PART!
    grid_diamond = make_doc("grid_diamond_one_off", [
        item(1, "Box 1", pos=(0, 10, 0), rot=(0, 45, 0), shape={"type": "box", "width": 80.0, "height": 20.0, "depth": 80.0}),
        item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "at": {"point": [-20.0, 20.0, -20.0], "normal": [0.0, 1.0, 0.0]}}),
        item(3, "Linear Pattern 1", suppressed=False,
             pattern={"source": 2, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 50.0, "count": 2,
                      "second_axis": "z", "second_spacing": 50.0, "second_count": 2}),
    ])
    want_diamond = "3 of 4 holes cut. The copy in row 2, column 2, lands off the part and removes nothing: check the pattern's spacing, count or plane"
    with open_window("trial", "item3_grid_diamond", grid_diamond) as w:
        w.press_tree_row("Linear Pattern 1")
        r = w.extract_readings()
        prop_blob = " | ".join(v for _, v in r["prop_texts"])
        ok = ("Linear Pattern 1 (3 of 4 cut)" in r["tree_rows"]) and (want_diamond in r["status"]) and (want_diamond in prop_blob)
        all_ok &= ok
        print(f"  [grid_diamond_one_off] ok={ok} status={r['status']!r}")
        results["grid_diamond_one_off"] = {"ok": ok, "status": r["status"]}

    # 2. Mirror-only notices: off the part, too close (0.0001), coincides (across middle XZ plane y=10)
    mirror_cases = [
        ("mirror_off", make_doc("mirror_off", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 60.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "at": {"point": [-10.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Mirror 1", suppressed=False, mirror={"source": 2, "whole_body": False, "plane": "yz", "offset": 40.0, "keep": True}),
        ]), "1 of 2 holes cut. The mirrored copy lands off the part and removes nothing: check the pattern's spacing, count or plane"),
        ("mirror_close", make_doc("mirror_close", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 60.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "at": {"point": [-10.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Mirror 1", suppressed=False, mirror={"source": 2, "whole_body": False, "plane": "yz", "offset": -9.99995, "keep": True}),
        ]), "1 of 2 holes cut. The mirrored copy is 0.0001 mm from Hole 1, closer than two bores can be told apart: it is left out"),
    ]
    for cname, path, want in mirror_cases:
        with open_window("trial", f"item3_{cname}", path) as w:
            w.press_tree_row("Mirror 1")
            r = w.extract_readings()
            prop_blob = " | ".join(v for _, v in r["prop_texts"])
            ok = ("Mirror 1 (1 of 2 cut)" in r["tree_rows"]) and (want in r["status"]) and (want in prop_blob)
            all_ok &= ok
            print(f"  [{cname}] ok={ok} status={r['status']!r}")
            results[cname] = {"ok": ok, "status": r["status"]}

    # 3. Direct-coordinate selection pick matching in hidden windows (trial):
    # Each twin widens the plate so the omitted copy lands on the part, and we click its bore rim!
    twins = [
        ("pick_count11", OUT_DIR / "pick_count11.solid.unchecked", "Top",
         (59.0, 10.0, 0.0), (130.0, 20.0, 30.0), (98.0, 20.0, 0.0),  # Copy 11 center (100,20,0), r=2 -> rim at (98,20,0)
         "Hole 1, copy 11 of Linear Pattern 1 wall"),
        ("pick_grid_r2c3", OUT_DIR / "pick_grid_r2c3.solid.unchecked", "Front",
         (10.0, 10.0, 10.0), (100.0, 80.0, 20.0), (37.0, 30.0, 20.0),  # r2c3 center (40,30,20), r=3 -> rim at (37,30,20)
         "Hole 1, the copy in row 2, column 3 of Linear Pattern 1 wall"),
        ("pick_circular_c3", OUT_DIR / "pick_circular_c3.solid.unchecked", "Top",
         (0.0, 10.0, 0.0), (100.0, 20.0, 100.0), (32.0, 20.0, 0.0),  # Copy 3 center (35,20,0), r=3 -> rim at (32,20,0)
         "Hole 1, copy 3 of Circular Pattern 1 wall"),
        ("pick_pat_of_mir", OUT_DIR / "pick_pat_of_mir.solid.unchecked", "Top",
         (10.0, 10.0, 0.0), (160.0, 20.0, 60.0), (62.0, 20.0, -10.0),  # Copy 2 mirrored center (65,20,-10), r=3 -> rim at (62,20,-10)
         "Hole 1, the copy of Mirror 1, copy 2 of Linear Pattern 1 wall"),
        ("pick_mir_of_pat", OUT_DIR / "pick_mir_of_pat.solid.unchecked", "Top",
         (20.0, 10.0, 0.0), (180.0, 20.0, 60.0), (67.0, 20.0, 0.0),  # Mirrored copy 2 center (70,20,0), r=3 -> rim at (67,20,0)
         "Hole 1, copy 2 of Linear Pattern 1, the copy of Mirror 1 wall"),
        ("pick_pts_under_pat", OUT_DIR / "pick_pts_under_pat.solid.unchecked", "Top",
         (25.0, 10.0, 0.0), (130.0, 20.0, 50.0), (67.5, 20.0, 0.0),  # Copy 3 Point 4 center (70,20,0), r=2.5 -> rim at (67.5,20,0)
         "Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall"),
    ]
    picks = []
    for label, path, view, center, size, target, want in twins:
        with open_window("trial", f"fast_{label}", path) as w:
            got = click_world(w, view, center, size, target, want)
            ok = want in got
            all_ok &= ok
            print(f"  [pick] {label}: ok={ok} -> {got!r}")
            picks.append({"label": label, "want": want, "got": got, "ok": ok})

    # 4. Supplementary Item 2 check: live owner removed (`Hole 1` removed -> `removed_owners` & `"(removed)"` matches main byte-for-byte!)
    owner_doc = make_doc("own_owner_removed", [
        item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 60.0, "height": 20.0, "depth": 40.0}),
        item(2, "Hole 1", suppressed=False,
             pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None], "anchor": [0.0, 20.0, 0.0]}],
             hole={"source": 1, "diameter": 8.0, "depth": None, "at": {"point": [0.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
        item(3, "Chamfer 1", suppressed=False,
             pick_names=[{"faces": [{"item": 1, "role": "top"}, {"item": 2, "role": "wall"}],
                          "description": "edge at Box 1 top / Hole 1 wall", "curve_labels": [None, None]}],
             chamfer={"source": 2, "size": 1.0, "edges": [[-4.0, 20.0, 0.0]]}),
    ])
    owner_res = {}
    for which in ("main", "trial"):
        with open_window(which, "item2_owner_removed", owner_doc) as w:
            w.press_tree_row("Hole 1")
            w.press_button("Remove Feature")
            w.wait_settled("after remove Hole 1")
            w.press_tree_row("Chamfer 1")
            r = w.extract_readings()
            w.save_doc()
            owner_res[which] = {"readings": r, "bytes": w.doc_path.read_bytes()}
    owner_eq_text = (owner_res["main"]["readings"] == owner_res["trial"]["readings"])
    owner_eq_bytes = (owner_res["main"]["bytes"] == owner_res["trial"]["bytes"])
    has_removed_word = "Hole 1 (removed)" in owner_res["trial"]["readings"]["build_state"]
    has_removed_owners = b'"removed_owners":[[2,"Hole 1"]]' in owner_res["trial"]["bytes"]
    all_ok &= (owner_eq_text and owner_eq_bytes and has_removed_word and has_removed_owners)
    print(f"  [owner_removed_n532] text_eq={owner_eq_text} bytes_eq={owner_eq_bytes} has_removed_word={has_removed_word} has_removed_owners={has_removed_owners}")
    print(f"    build_state: {owner_res['trial']['readings']['build_state']!r}")

    (REPORT_DIR / "item3_picks_results.json").write_text(json.dumps({
        "extra_notices": results,
        "picks": picks,
        "owner_removed": {
            "text_eq": owner_eq_text,
            "bytes_eq": owner_eq_bytes,
            "has_removed_word": has_removed_word,
            "has_removed_owners": has_removed_owners,
            "build_state": owner_res["trial"]["readings"]["build_state"],
        },
    }, indent=2))
    print("ITEM 3 PICKS & EXTRAS ALL OK:", all_ok)
    sys.exit(0 if all_ok else 1)


if __name__ == "__main__":
    main()
