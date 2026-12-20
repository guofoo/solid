#!/usr/bin/env python3
"""Item 3 & Item 7: Verify Hole notices by hand coordinates, selection pick matching, renames, count>9, nested repeats, and changelog sentences in hidden windows."""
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


def l_plate_items():
    """L-shaped Extrude on XY from z=0..20: X in [-40, 60], Y in [-30, 50], minus top-right notch X in [20, 60], Y in [10, 50].
    6-point polygon: (-40,-30) -> (60,-30) -> (60,10) -> (20,10) -> (20,50) -> (-40,50).
    """
    pts = [(-40.0, -30.0), (60.0, -30.0), (60.0, 10.0), (20.0, 10.0), (20.0, 50.0), (-40.0, 50.0)]
    points = [{"id": k + 1, "at": [x, y]} for k, (x, y) in enumerate(pts)]
    curves = [{"id": k + 1, "number": k + 1, "type": "line", "a": k + 1, "b": (k + 1) % 6 + 1} for k in range(6)]
    return [
        item(1, "Sketch 1", sketch={"plane": "xy", "next_ids": [7, 7, 2], "points": points, "curves": curves,
                                    "constraints": [], "outlines": [{"id": 1, "curves": [1, 2, 3, 4, 5, 6]}]}),
        item(2, "Extrude 1", extrude={"sketch": 1, "height": 20.0, "both": False, "draft": 0.0}),
    ]


def build_notice_cases():
    cases = {}

    # 1. Grid (3 cols x 2 rows) on L-plate: ONLY row 2, column 3 is off the part!
    # Seed at (-20, -10, 20), X spacing 30 (cols at X=-20, +10, +40), Y spacing 40 (rows at Y=-10, +30).
    # Hand coords:
    #   row 1, col 1: (-20, -10) -> inside L-plate (X in [-40,60], Y in [-30,10]) -> CUT
    #   row 1, col 2: (+10, -10) -> inside -> CUT
    #   row 1, col 3: (+40, -10) -> inside (Y=-10 < 10) -> CUT
    #   row 2, col 1: (-20, +30) -> inside (X=-20 < 20, Y=30 < 50) -> CUT
    #   row 2, col 2: (+10, +30) -> inside (X=10 < 20, Y=30 < 50) -> CUT
    #   row 2, col 3: (+40, +30) -> in notch (X>20 and Y>10) -> OFF PART!
    cases["grid_one_off"] = {
        "doc": make_doc("grid_one_off", l_plate_items() + [
            item(3, "Hole 1", suppressed=False,
                 hole={"source": 2, "diameter": 6.0, "depth": None, "at": {"point": [-20.0, -10.0, 20.0], "normal": [0.0, 0.0, 1.0]}}),
            item(4, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 3, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 30.0, "count": 3,
                          "second_axis": "y", "second_spacing": 40.0, "second_count": 2}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (5 of 6 cut)",
        "expected_notice": "5 of 6 holes cut. The copy in row 2, column 3, lands off the part and removes nothing: check the pattern's spacing, count or plane",
        "hand": "L-plate X[-40,60]xY[-30,50] minus notch X[20,60]xY[10,50]; row 2 col 3 at (40,30) is in notch, 5 others inside",
    }

    # 2. Changelog: 2x2 grid columns 0.0001 apart (Box 100x20x100 on XZ top Y=20)
    cases["grid_2x2_close"] = {
        "doc": make_doc("grid_2x2_close", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 100.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 2.0, "depth": None, "at": {"point": [-10.0, 20.0, -10.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 0.0001, "count": 2,
                          "second_axis": "z", "second_spacing": 30.0, "second_count": 2}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (2 of 4 cut)",
        "expected_notice": "2 of 4 holes cut. The copy in row 1, column 2, is 0.0001 mm from Hole 1, closer than two bores can be told apart: it is left out. The copy in row 2, column 2, is 0.0001 mm from the copy in row 2, column 1, closer than two bores can be told apart: it is left out",
        "hand": "cols at X=-10, -9.9999 (0.0001 apart); rows at Z=-10, +20",
    }

    # 3. Changelog: 3x3 grid columns 0.0001 apart
    cases["grid_3x3_close"] = {
        "doc": make_doc("grid_3x3_close", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 100.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 2.0, "depth": None, "at": {"point": [-10.0, 20.0, -20.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 0.0001, "count": 3,
                          "second_axis": "z", "second_spacing": 20.0, "second_count": 3}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (6 of 9 cut)",
        "expected_notice": "6 of 9 holes cut. The copy in row 1, column 2, is 0.0001 mm from Hole 1, closer than two bores can be told apart: it is left out. The copy in row 2, column 2, is 0.0001 mm from the copy in row 2, column 1, closer than two bores can be told apart: it is left out. The copy in row 3, column 2, is 0.0001 mm from the copy in row 3, column 1, closer than two bores can be told apart: it is left out",
        "hand": "col 2 at +0.0001 left out; col 3 at +0.0002 cut; across 3 rows",
    }

    # 4. Circular Pattern: 4 copies 360° about Y at (0,0,0), Box X[-50,30] Z[-40,40] (centered at X=-10, width 80, depth 80).
    # Hole at (-35, 20, 0) -> radius 35 from origin:
    #   Copy 1 (0°):   (-35, 0)  -> inside X[-50,30] -> CUT
    #   Copy 2 (90°):  (0, -35) or (0, +35) -> inside X[-50,30] Z[-40,40] -> CUT
    #   Copy 3 (180°): (+35, 0)  -> X=35 > 30 -> OFF PART!
    #   Copy 4 (270°): (0, +35) or (0, -35) -> inside -> CUT
    cases["circular_copy3_off"] = {
        "doc": make_doc("circular_copy3_off", [
            item(1, "Box 1", pos=(-10, 10, 0), shape={"type": "box", "width": 80.0, "height": 20.0, "depth": 80.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-35.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Circular Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "circular", "axis": "y", "center": [0.0, 0.0, 0.0], "angle": 360.0, "count": 4}),
        ]),
        "row": "Circular Pattern 1",
        "expected_caption": "Circular Pattern 1 (3 of 4 cut)",
        "expected_notice": "3 of 4 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane",
        "hand": "Box X[-50,30] Z[-40,40]; R=35: Copy 1 (-35,0), Copy 2 (0,±35), Copy 4 (0,∓35) inside; Copy 3 (+35,0) off part",
    }

    # 5. Changelog: Circular Pattern of 6 about Hole's own axis -> Copies 2..6 coincide with Hole 1
    cases["circular_6_coincide"] = {
        "doc": make_doc("circular_6_coincide", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 60.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [0.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Circular Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "circular", "axis": "y", "center": [0.0, 0.0, 0.0], "angle": 360.0, "count": 6}),
        ]),
        "row": "Circular Pattern 1",
        "expected_caption": "Circular Pattern 1 (1 of 6 cut)",
        "expected_notice": "1 of 6 holes cut. " + ". ".join(
            f"Copy {n} lands where Hole 1 has already cut, and its drill fits entirely within that cut" for n in range(2, 7)
        ),
        "hand": "Axis (0,y,0) equals Hole 1 axis: all 5 copies coincide with Hole 1",
    }

    # 6. Pattern of a Mirror (Hole 1 -> Mirror 1 -> Linear Pattern 1), plus rename test!
    # Box X[-60, 60] Z[-30, 30]. Hole 1 at (-10, 20, -10). Mirror 1 across YZ x=0 -> (+10, 20, -10).
    # Linear Pattern 1 along X spacing 55 count 2:
    #   Copy 1: (-10, -10) CUT, (+10, -10) CUT
    #   Copy 2: (+45, -10) CUT, (+65, -10) OFF PART!
    cases["pattern_of_mirror"] = {
        "doc": make_doc("pattern_of_mirror", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 120.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-10.0, 20.0, -10.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Mirror 1", suppressed=False, mirror={"source": 2, "whole_body": False, "plane": "yz", "offset": 0.0, "keep": True}),
            item(4, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "x", "spacing": 55.0, "count": 2}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (3 of 4 cut)",
        "expected_notice": "3 of 4 holes cut. At copy 2, Hole 1 in the copy of Mirror 1 lands off the part and removes nothing: check the pattern's spacing, count or plane",
        "hand": "Box X[-60,60]; Copy 1: -10 & +10; Copy 2: +45 (in) & +65 (off: mirrored copy)",
        "rename": ("Mirror 1", "Twin Side", "3 of 4 holes cut. At copy 2, Hole 1 in the copy of Twin Side lands off the part and removes nothing: check the pattern's spacing, count or plane"),
    }

    # 7. Mirror of a Pattern (Hole 1 -> Linear Pattern 1 -> Mirror 1), plus rename test!
    # Box X[-60, 60] Z[-30, 30]. Hole 1 at (-50, 20, 0). Linear Pattern 1 along X spacing 20 count 3 -> -50, -30, -10.
    # Mirror 1 across YZ at offset 15 -> 2*15 - X = 30 - X:
    #   Hole 1 (-50) -> +80 OFF PART!
    #   Copy 2 (-30) -> +60 ON EDGE... let's use offset 20 (2*20 - X = 40 - X):
    #     Hole 1 (-50) -> +90 OFF PART
    #     Copy 2 (-30) -> +70 OFF PART
    #     Copy 3 (-10) -> +50 ON PART!
    cases["mirror_of_pattern"] = {
        "doc": make_doc("mirror_of_pattern", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 120.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-50.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "linear", "axis": "x", "spacing": 20.0, "count": 3}),
            item(4, "Mirror 1", suppressed=False, mirror={"source": 3, "whole_body": False, "plane": "yz", "offset": 20.0, "keep": True}),
        ]),
        "row": "Mirror 1",
        "expected_caption": "Mirror 1 (4 of 6 cut)",
        "expected_notice": "4 of 6 holes cut. At the mirrored copy, Hole 1 lands off the part and removes nothing: check the pattern's spacing, count or plane. At the mirrored copy, Hole 1 in copy 2 of Linear Pattern 1 lands off the part and removes nothing: check the pattern's spacing, count or plane",
        "hand": "Box X[-60,60]; seed -50,-30,-10 all in; mirrored across x=20 -> +90(off), +70(off), +50(in)",
        "rename": ("Linear Pattern 1", "Bolt Line", "4 of 6 holes cut. At the mirrored copy, Hole 1 lands off the part and removes nothing: check the pattern's spacing, count or plane. At the mirrored copy, Hole 1 in copy 2 of Bolt Line lands off the part and removes nothing: check the pattern's spacing, count or plane"),
    }

    # 8. One Hole at several sketch points (Points 1, 4, 5 with 2 & 3 deleted): Point 5 0.0001 from Point 4 (changelog!)
    cases["sketch_points_close"] = {
        "doc": make_doc("sketch_points_close", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 60.0}),
            item(2, "Sketch 1", pos=(0, 20, 0),
                 pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                 sketch={"plane": "xz", "support": {"body": 1, "origin": [0.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                         "next_ids": [6, 1, 1],
                         "points": [{"id": 1, "at": [-20.0, 0.0]}, {"id": 4, "at": [10.0, 0.0]}, {"id": 5, "at": [10.0001, 0.0]}],
                         "curves": [], "constraints": [], "outlines": []}),
            item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "sketch": 2, "from": "front"}),
        ]),
        "row": "Hole 1",
        "expected_caption": "Hole 1 (2 of 3 cut)",
        "expected_notice": "2 of 3 holes cut. The hole at Point 5 is 0.0001 mm from the hole at Point 4, closer than two bores can be told apart: it is left out",
        "hand": "Points 1(-20,0), 4(10,0), 5(10.0001,0): Point 5 is 0.0001 mm from Point 4",
    }

    # 9. One Hole at several points (1 & 4) under a 1D Linear Pattern (count 3, spacing 30): only copy 3's Point 4 off part!
    # Box X[-40, 60] (pos=(10,10,0), width 100). Point 1 at X=-25, Point 4 at X=+10.
    # Copy 1: P1=-25, P4=+10 (both in)
    # Copy 2: P1=+5,  P4=+40 (both in)
    # Copy 3: P1=+35 (in), P4=+70 (OFF PART since X>60!)
    cases["sketch_points_under_pattern"] = {
        "doc": make_doc("sketch_points_under_pattern", [
            item(1, "Box 1", pos=(10, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 50.0}),
            item(2, "Sketch 1", pos=(10, 20, 0),
                 pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                 sketch={"plane": "xz", "support": {"body": 1, "origin": [10.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                         "next_ids": [5, 1, 1],
                         "points": [{"id": 1, "at": [-35.0, 0.0]}, {"id": 4, "at": [0.0, 0.0]}],
                         "curves": [], "constraints": [], "outlines": []}),
            item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 5.0, "depth": None, "sketch": 2, "from": "front"}),
            item(4, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "x", "spacing": 30.0, "count": 3}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (5 of 6 cut)",
        "expected_notice": "5 of 6 holes cut. At copy 3, Hole 1 at Point 4 lands off the part and removes nothing: check the pattern's spacing, count or plane",
        "hand": "Box X[-40,60]; Sketch origin X=10 -> P1=-25, P4=10; Copy 1 (-25,10), Copy 2 (5,40), Copy 3 (35 in, 70 off)",
        "rename": ("Hole 1", "Dowel Bore", "5 of 6 holes cut. At copy 3, Dowel Bore at Point 4 lands off the part and removes nothing: check the pattern's spacing, count or plane"),
    }

    # 10. Changelog: Two sketch points in 2x2 grid with columns 0.0001 apart
    cases["sketch_points_in_grid_close"] = {
        "doc": make_doc("sketch_points_in_grid_close", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 100.0}),
            item(2, "Sketch 1", pos=(0, 20, 0),
                 pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                 sketch={"plane": "xz", "support": {"body": 1, "origin": [0.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                         "next_ids": [5, 1, 1],
                         "points": [{"id": 1, "at": [-10.0, 0.0]}, {"id": 4, "at": [10.0, 0.0]}],
                         "curves": [], "constraints": [], "outlines": []}),
            item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "sketch": 2, "from": "front"}),
            item(4, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 3, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 0.0001, "count": 2,
                          "second_axis": "z", "second_spacing": 30.0, "second_count": 2}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (4 of 8 cut)",
        "expected_notice": (
            "4 of 8 holes cut. "
            "At the copy in row 1, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1, closer than two bores can be told apart: it is left out. "
            "At the copy in row 1, column 2, Hole 1 at Point 4 is 0.0001 mm from Hole 1 at Point 4, closer than two bores can be told apart: it is left out. "
            "At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1 in the copy in row 2, column 1, closer than two bores can be told apart: it is left out. "
            "At the copy in row 2, column 2, Hole 1 at Point 4 is 0.0001 mm from Hole 1 at Point 4 in the copy in row 2, column 1, closer than two bores can be told apart: it is left out"
        ),
        "hand": "2x2 grid with X spacing 0.0001, Z spacing 30; Points 1(-10,0) & 4(10,0)",
    }

    # 11. Count above nine: 12 copies along X spacing 10, Box X[-6, 94] (pos=(44,10,0), width 100)
    # Hand coords: Copies 1..10 at X=0,10,...,90 (all strictly in [-6,94]); Copy 11 at X=100 (OFF), Copy 12 at X=110 (OFF).
    cases["count_above_nine"] = {
        "doc": make_doc("count_above_nine", [
            item(1, "Box 1", pos=(44, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 30.0}),
            item(2, "Hole 1", suppressed=False,
                 hole={"source": 1, "diameter": 4.0, "depth": None, "at": {"point": [0.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False,
                 pattern={"source": 2, "whole_body": False, "type": "linear", "axis": "x", "spacing": 10.0, "count": 12}),
        ]),
        "row": "Linear Pattern 1",
        "expected_caption": "Linear Pattern 1 (10 of 12 cut)",
        "expected_notice": (
            "10 of 12 holes cut. "
            "Copy 11 lands off the part and removes nothing: check the pattern's spacing, count or plane. "
            "Copy 12 lands off the part and removes nothing: check the pattern's spacing, count or plane"
        ),
        "hand": "Box X[-6,94]; Copies 1..10 at X=0..90 inside; Copy 11 at X=100 & Copy 12 at X=110 off part",
    }

    return cases


def probe_selection_match_windows():
    """On widened/cut twin plates, pick the actual bore walls in the hidden window to confirm selection words match the notice words."""
    picks_report = []

    # A. Widened 12-copy Linear Pattern (Box X[-6, 124] so Copy 11 at X=100 & Copy 12 at X=110 cut) -> pick Copy 11 wall!
    # B. Widened 3x2 Grid on full rectangle (so row 2, col 3 at (40,30) cuts) -> pick row 2 col 3 wall!
    # C. Widened Circular Pattern 4x360° (so Copy 3 at (+35, 0) cuts) -> pick Copy 3 wall!
    # D. Widened Pattern of Mirror (so Copy 2's mirrored copy at (+65, -10) cuts) -> pick that wall!
    # E. Widened Mirror of Pattern (so mirrored Copy 2 at (+70, 0) cuts) -> pick that wall!
    # F. Widened Sketch Points under Pattern (so Copy 3's Point 4 at (+70, 0) cuts) -> pick that wall!
    # Notice: to click bore walls reliably in Top view (slightly tilted so the cylindrical wall is visible!), let's use Front/Top + slight orbit OR pick the top rim edge (`edge at ... top / Hole 1 ... wall`) in Top view!
    # Picking the bore's rim edge in Top view shows the EXACT selection words for the bore (`Selected edge at Box 1 top / Hole 1, copy 11 of Linear Pattern 1 wall`)!
    twins = [
        ("pick_count11", make_doc("pick_count11", [
            item(1, "Box 1", pos=(59, 10, 0), shape={"type": "box", "width": 130.0, "height": 20.0, "depth": 30.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 4.0, "depth": None, "at": {"point": [0.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False, pattern={"source": 2, "whole_body": False, "type": "linear", "axis": "x", "spacing": 10.0, "count": 12}),
        ]), "Top", "Hole 1, copy 11 of Linear Pattern 1 wall"),
        ("pick_grid_r2c3", make_doc("pick_grid_r2c3", [
            item(1, "Box 1", pos=(10, 10, 10), shape={"type": "box", "width": 100.0, "height": 80.0, "depth": 20.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-20.0, -10.0, 20.0], "normal": [0.0, 0.0, 1.0]}}),
            item(3, "Linear Pattern 1", suppressed=False, pattern={"source": 2, "whole_body": False, "type": "linear_grid", "axis": "x", "spacing": 30.0, "count": 3, "second_axis": "y", "second_spacing": 40.0, "second_count": 2}),
        ]), "Front", "Hole 1, the copy in row 2, column 3 of Linear Pattern 1 wall"),
        ("pick_circular_c3", make_doc("pick_circular_c3", [
            item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 100.0, "height": 20.0, "depth": 100.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-35.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Circular Pattern 1", suppressed=False, pattern={"source": 2, "whole_body": False, "type": "circular", "axis": "y", "center": [0.0, 0.0, 0.0], "angle": 360.0, "count": 4}),
        ]), "Top", "Hole 1, copy 3 of Circular Pattern 1 wall"),
        ("pick_pat_of_mir", make_doc("pick_pat_of_mir", [
            item(1, "Box 1", pos=(10, 10, 0), shape={"type": "box", "width": 160.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-10.0, 20.0, -10.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Mirror 1", suppressed=False, mirror={"source": 2, "whole_body": False, "plane": "yz", "offset": 0.0, "keep": True}),
            item(4, "Linear Pattern 1", suppressed=False, pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "x", "spacing": 55.0, "count": 2}),
        ]), "Top", "Hole 1, the copy of Mirror 1, copy 2 of Linear Pattern 1 wall"),
        ("pick_mir_of_pat", make_doc("pick_mir_of_pat", [
            item(1, "Box 1", pos=(20, 10, 0), shape={"type": "box", "width": 180.0, "height": 20.0, "depth": 60.0}),
            item(2, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-50.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
            item(3, "Linear Pattern 1", suppressed=False, pattern={"source": 2, "whole_body": False, "type": "linear", "axis": "x", "spacing": 20.0, "count": 3}),
            item(4, "Mirror 1", suppressed=False, mirror={"source": 3, "whole_body": False, "plane": "yz", "offset": 20.0, "keep": True}),
        ]), "Top", "Hole 1, copy 2 of Linear Pattern 1, the copy of Mirror 1 wall"),
        ("pick_pts_under_pat", make_doc("pick_pts_under_pat", [
            item(1, "Box 1", pos=(25, 10, 0), shape={"type": "box", "width": 130.0, "height": 20.0, "depth": 50.0}),
            item(2, "Sketch 1", pos=(10, 20, 0),
                 pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                 sketch={"plane": "xz", "support": {"body": 1, "origin": [10.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                         "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-35.0, 0.0]}, {"id": 4, "at": [0.0, 0.0]}],
                         "curves": [], "constraints": [], "outlines": []}),
            item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 5.0, "depth": None, "sketch": 2, "from": "front"}),
            item(4, "Linear Pattern 1", suppressed=False, pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "x", "spacing": 30.0, "count": 3}),
        ]), "Top", "Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall"),
    ]

    for label, path, view, want_substr in twins:
        with open_window("trial", label, path) as w:
            w.press_button("Select")
            w.press_button(view)
            w.press_button("Fit")
            w.wait_settled("after view Fit")
            cx, cy, cw, ch = w.canvas_bounds()
            found = None
            # Coarse-to-fine sweep over the canvas to click the target bore rim
            for dy in range(-int(ch * 0.35), int(ch * 0.36), 14):
                for dx in range(-int(cw * 0.42), int(cw * 0.43), 12):
                    px = int(cx + cw / 2 + dx)
                    py = int(cy + ch / 2 + dy)
                    w.rc("mouse", "k=move", f"x={px}", f"y={py}", "wait=1")
                    r = w.extract_readings()
                    if want_substr in r["status"]:
                        w.click_xy(px, py)
                        w.wait_settled("after pick")
                        r2 = w.extract_readings()
                        found = r2["status"]
                        break
                if found:
                    break
            print(f"  [pick] {label}: matched={bool(found)} -> {found!r}")
            picks_report.append({"label": label, "want": want_substr, "got": found, "matched": bool(found)})
    return picks_report


def main():
    cases = build_notice_cases()
    results = {}
    all_ok = True

    print("=== Item 3 & 7: Notice verification in hidden windows (trial) ===")
    for cname, cfg in cases.items():
        with open_window("trial", f"item3_{cname}", cfg["doc"]) as w:
            w.press_tree_row(cfg["row"])
            r = w.extract_readings()
            caption_ok = cfg["expected_caption"] in r["tree_rows"]
            # Properties shows the notice in build_state or selection_note or prop_texts; status bar shows it too
            prop_blob = " | ".join(v for _, v in r["prop_texts"])
            in_status = cfg["expected_notice"] in r["status"]
            in_props = (cfg["expected_notice"] in r["build_state"]) or (cfg["expected_notice"] in r["selection_note"]) or (cfg["expected_notice"] in prop_blob)
            ok = caption_ok and in_status and in_props
            if not ok:
                all_ok = False
            print(f"  [{cname}] ok={ok} (cap={caption_ok}, status={in_status}, props={in_props})")
            if not ok:
                print(f"    WANT CAP   : {cfg['expected_caption']!r} in {r['tree_rows']}")
                print(f"    WANT NOTICE: {cfg['expected_notice']!r}")
                print(f"    GOT STATUS : {r['status']!r}")
                print(f"    GOT BSTATE : {r['build_state']!r}")
                print(f"    GOT PROPS  : {prop_blob!r}")

            rename_res = None
            if "rename" in cfg:
                target_row, new_name, want_after = cfg["rename"]
                w.press_tree_row(target_row)
                w.type_field_by_path_suffix("name", new_name)
                w.wait_settled(f"after rename {target_row} -> {new_name}")
                w.press_tree_row(cfg["row"])
                r2 = w.extract_readings()
                prop_blob2 = " | ".join(v for _, v in r2["prop_texts"])
                rn_ok = (want_after in r2["status"]) and (
                    (want_after in r2["build_state"]) or (want_after in r2["selection_note"]) or (want_after in prop_blob2)
                )
                if not rn_ok:
                    all_ok = False
                print(f"    [rename {target_row} -> {new_name}] ok={rn_ok}")
                if not rn_ok:
                    print(f"      WANT: {want_after!r}")
                    print(f"      GOT STATUS: {r2['status']!r}")
                    print(f"      GOT PROPS : {prop_blob2!r}")
                rename_res = {"target": target_row, "new_name": new_name, "ok": rn_ok, "status": r2["status"]}

            results[cname] = {
                "ok": ok,
                "caption_ok": caption_ok,
                "in_status": in_status,
                "in_props": in_props,
                "status": r["status"],
                "hand": cfg["hand"],
                "rename": rename_res,
            }

    print("=== Item 3: Selection pick matching in hidden windows (trial) ===")
    picks = probe_selection_match_windows()
    if not all(p["matched"] for p in picks):
        all_ok = False

    (REPORT_DIR / "item3_results.json").write_text(json.dumps({"notices": results, "picks": picks}, indent=2))
    print("ITEM 3 ALL OK:", all_ok)
    sys.exit(0 if all_ok else 1)


if __name__ == "__main__":
    main()
