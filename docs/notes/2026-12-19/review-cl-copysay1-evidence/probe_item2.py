#!/usr/bin/env python3
"""Item 2: The cut's byte-for-byte and text rule on documents of our own in hidden windows of main and trial."""
import json
import math
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).parent))
from winlib import open_window, REPORT_DIR

OWN_DIR = REPORT_DIR / "own_docs"
OWN_DIR.mkdir(parents=True, exist_ok=True)


def make_json_doc(filename, items, version=34):
    path = OWN_DIR / filename
    doc = {
        "format": "solid-document",
        "version": version,
        "units": "mm",
        "next_id": max(i["id"] for i in items) + 1,
        "items": items,
    }
    path.write_text(json.dumps(doc, indent=2))
    return path


def base_item(i, name, pos=(0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.0), **extra):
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


def build_own_fixtures():
    docs = {}

    # 1. LinearRow (1D) feature pattern of a Hole at sketch points 1 & 4 + Chamfer on copy 2 rim
    docs["linear_row"] = make_json_doc("own_linear_row.solid.unchecked", [
        base_item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 90.0, "height": 20.0, "depth": 50.0}),
        base_item(2, "Sketch 1", pos=(0, 20, 0),
                  pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                  sketch={"plane": "xz", "support": {"body": 1, "origin": [0.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                          "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-30.0, 0.0]}, {"id": 4, "at": [-15.0, 0.0]}],
                          "curves": [], "constraints": [], "outlines": []}),
        base_item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 6.0, "depth": None, "sketch": 2, "from": "front"}),
        base_item(4, "Linear Pattern 1", suppressed=False,
                  pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "z", "spacing": 12.0, "count": 3}),
        base_item(5, "Chamfer 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top"}, {"item": 3, "role": "wall", "parents": [{"item": 3, "role": "instance 4", "arity": 0}, {"item": 4, "role": "instance 1", "arity": 0}]}],
                               "description": "edge at Box 1 top / Hole 1 at Point 4, copy 2 of Linear Pattern 1 wall",
                               "curve_labels": [None, None]}],
                  chamfer={"source": 4, "size": 0.8, "edges": [[-18.0, 20.0, 12.0]]}),
    ])

    # 2. LinearGrid (2D) whole-body pattern of Extrude + Fillet on row 2, col 3 edge
    docs["linear_grid"] = make_json_doc("own_linear_grid.solid.unchecked", [
        base_item(1, "Sketch 1",
                  sketch={"plane": "xy", "next_ids": [5, 5, 5],
                          "points": [{"id": 1, "at": [-6.0, -6.0]}, {"id": 2, "at": [6.0, -6.0]}, {"id": 3, "at": [6.0, 6.0]}, {"id": 4, "at": [-6.0, 6.0]}],
                          "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3},
                                     {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}],
                          "constraints": [], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": True}]}),
        base_item(2, "Extrude 1", extrude={"sketch": 1, "height": 16.0, "both": False, "draft": 0.0}),
        base_item(3, "Linear Pattern 1", suppressed=False,
                  pattern={"source": 2, "whole_body": True, "type": "linear_grid", "axis": "x", "spacing": 25.0, "count": 3,
                           "second_axis": "y", "second_spacing": 22.0, "second_count": 2}),
        base_item(4, "Fillet 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 2, "role": "side", "curve": 2, "parents": [{"item": 3, "role": "instance 202", "arity": 0}]},
                                         {"item": 2, "role": "top", "parents": [{"item": 2, "role": "outline 1", "arity": 0}, {"item": 3, "role": "instance 202", "arity": 0}]}],
                               "description": "Extrude 1, the copy in row 2, column 3 of Linear Pattern 1 edge (Line 2 / end)",
                               "curve_labels": ["Line 2", None]}],
                  fillet={"source": 3, "radius": 1.0, "edges": [[56.0, 22.0, 16.0]]}),
    ])

    # 3. Circular Pattern of feature Hole + Chamfer on copy 3 (turned 180 deg)
    docs["circular"] = make_json_doc("own_circular.solid.unchecked", [
        base_item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 80.0, "height": 20.0, "depth": 80.0}),
        base_item(2, "Hole 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None], "anchor": [-20.0, 20.0, 0.0]}],
                  hole={"source": 1, "diameter": 6.0, "depth": None, "at": {"point": [-20.0, 20.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
        base_item(3, "Circular Pattern 1", suppressed=False,
                  pattern={"source": 2, "whole_body": False, "type": "circular", "axis": "y", "center": [0.0, 0.0, 0.0], "angle": 360.0, "count": 4}),
        base_item(4, "Chamfer 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top"}, {"item": 2, "role": "wall", "parents": [{"item": 3, "role": "instance 2", "arity": 0}]}],
                               "description": "edge at Box 1 top / Hole 1, copy 3 of Circular Pattern 1 wall",
                               "curve_labels": [None, None]}],
                  chamfer={"source": 3, "size": 0.8, "edges": [[17.0, 20.0, 0.0]]}),
    ])

    # 4. Mirror (whole body) with Sketch on mirrored copy's top face + Extrude (checks Heading + failure detail)
    docs["mirror_sketch"] = make_json_doc("own_mirror_sketch.solid.unchecked", [
        base_item(1, "Box 1", pos=(-25, 0, 0), shape={"type": "box", "width": 20.0, "height": 14.0, "depth": 20.0}),
        base_item(2, "Mirror 1", suppressed=False, mirror={"source": 1, "whole_body": True, "plane": "yz", "offset": 0.0, "keep": True}),
        base_item(3, "Sketch 1", pos=(25, 7, 0),
                  pick_names=[{"faces": [{"item": 1, "role": "top", "parents": [{"item": 2, "role": "instance 1", "arity": 0}]}],
                               "description": "the top of Box 1, the copy of Mirror 1", "curve_labels": [None]}],
                  sketch={"plane": "xz", "support": {"body": 2, "origin": [25.0, 7.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                          "next_ids": [2, 2, 2], "points": [{"id": 1, "at": [0.0, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "circle", "center": 1, "radius": 4.0}],
                          "constraints": [], "outlines": [{"id": 1, "curves": [1]}]}),
        base_item(4, "Extrude 1", extrude={"sketch": 3, "height": 8.0, "both": False, "draft": 0.0}),
    ])

    # 5. Nested repeats (Linear Pattern + Mirror) + Renames of repeat, Hole, Box + remove Mirror + remove Hole (tests removed_owners!)
    docs["nested_rename"] = make_json_doc("own_nested_rename.solid.unchecked", [
        base_item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 90.0, "height": 20.0, "depth": 60.0}),
        base_item(2, "Sketch 1", pos=(0, 20, 0),
                  pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                  sketch={"plane": "xz", "support": {"body": 1, "origin": [0.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                          "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-25.0, 0.0]}, {"id": 4, "at": [-15.0, 0.0]}],
                          "curves": [], "constraints": [], "outlines": []}),
        base_item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 5.0, "depth": None, "sketch": 2, "from": "front"}),
        base_item(4, "Linear Pattern 1", suppressed=False,
                  pattern={"source": 3, "whole_body": False, "type": "linear", "axis": "z", "spacing": 10.0, "count": 3}),
        base_item(5, "Mirror 1", suppressed=False, mirror={"source": 4, "whole_body": False, "plane": "yz", "offset": 0.0, "keep": True}),
        base_item(6, "Chamfer 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top"},
                                         {"item": 3, "role": "wall", "parents": [{"item": 3, "role": "instance 4", "arity": 0}, {"item": 4, "role": "instance 2", "arity": 0}, {"item": 5, "role": "instance 1", "arity": 0}]}],
                               "description": "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall",
                               "curve_labels": [None, None]}],
                  chamfer={"source": 5, "size": 0.8, "edges": [[12.5, 20.0, 20.0]]}),
    ])

    # 6. File carrying the old `removed_repeats` key (plus `removed_owners`)
    docs["old_removed_repeats"] = make_json_doc("own_old_removed_repeats.solid.unchecked", [
        base_item(1, "Box 1", pos=(0, 10, 0), shape={"type": "box", "width": 70.0, "height": 20.0, "depth": 50.0}),
        base_item(2, "Sketch 1", pos=(0, 20, 0),
                  pick_names=[{"faces": [{"item": 1, "role": "top"}], "description": "the top of Box 1", "curve_labels": [None]}],
                  sketch={"plane": "xz", "support": {"body": 1, "origin": [0.0, 10.0, 0.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0], "separate": False},
                          "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-20.0, 0.0]}, {"id": 4, "at": [-10.0, 0.0]}],
                          "curves": [], "constraints": [], "outlines": []}),
        base_item(3, "Hole 1", suppressed=False, hole={"source": 1, "diameter": 5.0, "depth": None, "sketch": 2, "from": "front"}),
        base_item(5, "Chamfer 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top"},
                                         {"item": 3, "role": "wall", "parents": [{"item": 3, "role": "instance 4", "arity": 0}, {"item": 4, "role": "instance 2", "arity": 0}]}],
                               "description": "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall",
                               "curve_labels": [None, None],
                               "removed_owners": [[4, "Linear Pattern 1"]],
                               "removed_repeats": [[4, "Linear Pattern 1", "linear_row"]]}],
                  chamfer={"source": 3, "size": 0.8, "edges": [[-12.5, 20.0, 16.0]]}),
    ])

    # 7. Shell on Circular Pattern copy (whole body)
    docs["shell_circular"] = make_json_doc("own_shell_circular.solid.unchecked", [
        base_item(1, "Box 1", pos=(-25, 0, 0), shape={"type": "box", "width": 16.0, "height": 16.0, "depth": 16.0}),
        base_item(2, "Circular Pattern 1", suppressed=False,
                  pattern={"source": 1, "whole_body": True, "type": "circular", "axis": "y", "center": [0.0, 0.0, 0.0], "angle": 180.0, "count": 2}),
        base_item(3, "Shell 1", suppressed=False,
                  pick_names=[{"faces": [{"item": 1, "role": "top", "parents": [{"item": 2, "role": "instance 1", "arity": 0}]}],
                               "description": "the top of Box 1, copy 2 of Circular Pattern 1", "curve_labels": [None]}],
                  shell={"source": 2, "thickness": 2.0, "open": {"point": [25.0, 8.0, 0.0], "normal": [0.0, 1.0, 0.0]}}),
    ])

    return docs


def run_remove_alone_case(which, case_name, src, repeat_row, holder_row, use_delete_only=False):
    out = {}
    with open_window(which, f"item2_{case_name}", src) as w:
        w.press_tree_row(holder_row)
        out["standing"] = w.extract_readings()

        # Remove repeat alone
        w.press_tree_row(repeat_row)
        if use_delete_only:
            w.press_button("Delete")
            w.wait_settled("delete dialog")
            # Find the "Only ..." button in the delete dialog
            nodes = w.ui_json()
            only_btn = next((n for n in nodes if n.get("role") == "button" and (n.get("name") or "").startswith("Only ")), None)
            if only_btn is not None:
                w.rc("ui", "act", f"node={only_btn['id']}", "press", "wait=1")
            w.wait_settled("after Delete Only")
        else:
            w.press_button("Remove Feature")
            w.wait_settled("after Remove Feature")

        w.press_tree_row(holder_row)
        out["removed"] = w.extract_readings()
        w.save_doc()
        out["removed_bytes"] = w.doc_path.read_bytes()
        saved_removed = REPORT_DIR / "runs" / f"item2_{case_name}_{which}_removed.solid.unchecked"
        saved_removed.write_bytes(out["removed_bytes"])

        # Undo
        w.undo()
        w.press_tree_row(holder_row)
        out["undo"] = w.extract_readings()
        w.save_doc()
        out["undo_bytes"] = w.doc_path.read_bytes()

        # Redo
        w.redo()
        w.press_tree_row(holder_row)
        out["redo"] = w.extract_readings()
        w.save_doc()
        out["redo_bytes"] = w.doc_path.read_bytes()

    # Cold reopen
    with open_window(which, f"item2_{case_name}_cold", saved_removed) as w2:
        w2.press_tree_row(holder_row)
        out["cold"] = w2.extract_readings()
        w2.save_doc()
        out["cold_bytes"] = w2.doc_path.read_bytes()

    return out


def run_edges_keep_probe(which, src):
    """Rename Linear Pattern 1 -> Bolt Row, remove alone, then Chamfer 1 -> Edges, keep lost edge + add Point 4 rim, Finish, Save, Undo, Redo, cold."""
    out = {}
    with open_window(which, "item2_edges_keep", src) as w:
        # Rename Linear Pattern 1 -> Bolt Row
        w.press_tree_row("Linear Pattern 1")
        w.type_field_by_path_suffix("name", "Bolt Row")
        w.wait_settled("after rename Bolt Row")

        # Remove Bolt Row alone
        w.press_tree_row("Bolt Row")
        w.press_button("Remove Feature")
        w.wait_settled("after remove Bolt Row")

        w.press_tree_row("Chamfer 1")
        out["before_edges"] = w.extract_readings()
        w.save_doc()
        out["before_edges_bytes"] = w.doc_path.read_bytes()

        # Top view + Fit, enter Edges mode
        w.press_button("Select")
        w.press_button("Top")
        w.press_button("Fit")
        w.wait_settled("after Top Fit")
        w.press_tree_row("Chamfer 1")
        w.press_button("Edges")
        w.wait_settled("in Edges mode")
        out["in_edges"] = w.extract_readings()

        # Click the original Hole 1 at Point 4 rim on the Top view.
        # Box is 90x20x50 centered at X=0, Z=0 (Y=0..20). Point 4 is at X=-15, Z=0, radius 3 -> rim at (-18, 20, 0) or (-12, 20, 0).
        # Let's probe with canvas coordinates using the same Fit projection as solid (dist ~ sqrt(90^2+20^2+50^2) or sweep a small grid around X=-18.. -12, Z=0 until 2 edges picked!)
        cx, cy, cw, ch = w.canvas_bounds()
        # In Top view, X goes right, Z goes down (or up). Let's check exact screen pixel for Point 4 rim (-15 +/- 3, 0).
        # Box width 90, depth 50, height 20 -> bounding sphere diameter ~104.88, radius ~52.44.
        # Fit distance ~ 52.44 * something; let's probe hover along X from -25% to -10% of canvas height at center Y to find "edge at Box 1 top / Hole 1 at Point 4 wall"!
        found_xy = None
        for dx_px in range(-180, -30, 5):
            px = cx + cw / 2.0 + dx_px
            py = cy + ch / 2.0
            w.rc("mouse", "k=move", f"x={int(px)}", f"y={int(py)}", "wait=1")
            r = w.extract_readings()
            st = r["status"]
            if "Hole 1 at Point 4 wall" in st or "edge at Box 1 top / Hole 1 at Point 4" in st:
                found_xy = (px, py)
                break
        if found_xy is None:
            # Also try slight vertical offsets (y +/- 20)
            for dy_px in (-15, 15, -30, 30):
                for dx_px in range(-220, 0, 6):
                    px = cx + cw / 2.0 + dx_px
                    py = cy + ch / 2.0 + dy_px
                    w.rc("mouse", "k=move", f"x={int(px)}", f"y={int(py)}", "wait=1")
                    r = w.extract_readings()
                    if "Hole 1 at Point 4" in r["status"]:
                        found_xy = (px, py)
                        break
                if found_xy is not None:
                    break
        assert found_xy is not None, f"{which}: could not hover Point 4 rim in Edges mode"
        w.click_xy(found_xy[0], found_xy[1], shift=True)
        w.wait_settled("after shift-click second edge")
        out["edges_two_picked"] = w.extract_readings()

        # Finish Edges
        w.press_button("Finish")
        w.wait_settled("after Finish Edges")
        w.press_tree_row("Chamfer 1")
        out["after_finish"] = w.extract_readings()
        w.save_doc()
        out["after_finish_bytes"] = w.doc_path.read_bytes()
        saved_edges = REPORT_DIR / "runs" / f"item2_edges_keep_{which}_after.solid.unchecked"
        saved_edges.write_bytes(out["after_finish_bytes"])

        # Undo Finish
        w.undo()
        w.press_tree_row("Chamfer 1")
        out["undo_finish"] = w.extract_readings()
        w.save_doc()
        out["undo_finish_bytes"] = w.doc_path.read_bytes()

        # Redo Finish
        w.redo()
        w.press_tree_row("Chamfer 1")
        out["redo_finish"] = w.extract_readings()
        w.save_doc()
        out["redo_finish_bytes"] = w.doc_path.read_bytes()

    # Cold reopen
    with open_window(which, "item2_edges_keep_cold", saved_edges) as w2:
        w2.press_tree_row("Chamfer 1")
        out["cold"] = w2.extract_readings()
        w2.save_doc()
        out["cold_bytes"] = w2.doc_path.read_bytes()

    return out


def run_nested_rename_probe(which, src):
    """Rename repeat & repeated row & stock, remove Mirror 1, then remove Hole 1 (live owner -> removed_owners), Undo, Redo, Save, cold."""
    out = {}
    with open_window(which, "item2_nested_rename", src) as w:
        w.press_tree_row("Linear Pattern 1")
        w.type_field_by_path_suffix("name", "Bolt Row")
        w.wait_settled("rename pattern")

        w.press_tree_row("Hole 1")
        w.type_field_by_path_suffix("name", "Mount Bore")
        w.wait_settled("rename hole")

        w.press_tree_row("Box 1")
        w.type_field_by_path_suffix("name", "Base Block")
        w.wait_settled("rename box")

        w.press_tree_row("Chamfer 1")
        out["after_renames"] = w.extract_readings()
        w.save_doc()
        out["after_renames_bytes"] = w.doc_path.read_bytes()

        # Remove Mirror 1 alone
        w.press_tree_row("Mirror 1")
        w.press_button("Remove Feature")
        w.wait_settled("remove Mirror 1")
        w.press_tree_row("Chamfer 1")
        out["after_mirror_rm"] = w.extract_readings()
        w.save_doc()
        out["after_mirror_rm_bytes"] = w.doc_path.read_bytes()

        # Remove Mount Bore (live owner -> triggers main's removed_owners "(removed)"!)
        w.press_tree_row("Mount Bore")
        w.press_button("Remove Feature")
        w.wait_settled("remove Mount Bore")
        w.press_tree_row("Chamfer 1")
        out["after_hole_rm"] = w.extract_readings()
        w.save_doc()
        out["after_hole_rm_bytes"] = w.doc_path.read_bytes()
        saved = REPORT_DIR / "runs" / f"item2_nested_rename_{which}.solid.unchecked"
        saved.write_bytes(out["after_hole_rm_bytes"])

        # Undo + Redo
        w.undo()
        w.press_tree_row("Chamfer 1")
        out["undo"] = w.extract_readings()
        w.redo()
        w.press_tree_row("Chamfer 1")
        out["redo"] = w.extract_readings()

    with open_window(which, "item2_nested_rename_cold", saved) as w2:
        w2.press_tree_row("Chamfer 1")
        out["cold"] = w2.extract_readings()
        w2.save_doc()
        out["cold_bytes"] = w2.doc_path.read_bytes()
    return out


def run_old_removed_repeats_probe(which, src):
    """Open file carrying old `removed_repeats` key: verify unknown-field warning, Chamfer texts, Save bytes, cold reopen."""
    out = {}
    with open_window(which, "item2_old_key", src) as w:
        out["on_open"] = w.extract_readings()
        w.press_tree_row("Chamfer 1")
        out["selected"] = w.extract_readings()
        w.save_doc()
        out["saved_bytes"] = w.doc_path.read_bytes()
        saved = REPORT_DIR / "runs" / f"item2_old_key_{which}.solid.unchecked"
        saved.write_bytes(out["saved_bytes"])

    with open_window(which, "item2_old_key_cold", saved) as w2:
        out["cold_on_open"] = w2.extract_readings()
        w2.press_tree_row("Chamfer 1")
        out["cold_selected"] = w2.extract_readings()
        w2.save_doc()
        out["cold_bytes"] = w2.doc_path.read_bytes()
    return out


def compare_pair(name, m, t):
    diffs = []
    byte_pairs = 0
    byte_eq = 0
    text_stages = 0
    text_eq = 0
    for k in m:
        if k.endswith("_bytes"):
            byte_pairs += 1
            if m[k] == t[k]:
                byte_eq += 1
            else:
                diffs.append(f"{name}.{k}: bytes differ (main={len(m[k])}B, trial={len(t[k])}B)")
        else:
            text_stages += 1
            if m[k] == t[k]:
                text_eq += 1
            else:
                for fk in m[k]:
                    if m[k][fk] != t[k][fk]:
                        diffs.append(f"{name}.{k}.{fk}:\n  MAIN : {m[k][fk]!r}\n  TRIAL: {t[k][fk]!r}")
    return byte_eq, byte_pairs, text_eq, text_stages, diffs


def main():
    docs = build_own_fixtures()
    cases = [
        ("linear_row_remove", lambda w: run_remove_alone_case(w, "linear_row", docs["linear_row"], "Linear Pattern 1", "Chamfer 1", False)),
        ("linear_row_delete_only", lambda w: run_remove_alone_case(w, "linear_row_del", docs["linear_row"], "Linear Pattern 1", "Chamfer 1", True)),
        ("linear_grid_remove", lambda w: run_remove_alone_case(w, "linear_grid", docs["linear_grid"], "Linear Pattern 1", "Fillet 1", False)),
        ("circular_remove", lambda w: run_remove_alone_case(w, "circular", docs["circular"], "Circular Pattern 1", "Chamfer 1", False)),
        ("mirror_sketch_remove", lambda w: run_remove_alone_case(w, "mirror_sketch", docs["mirror_sketch"], "Mirror 1", "Sketch 1", False)),
        ("shell_circular_remove", lambda w: run_remove_alone_case(w, "shell_circular", docs["shell_circular"], "Circular Pattern 1", "Shell 1", False)),
        ("nested_rename_and_owner_rm", lambda w: run_nested_rename_probe(w, docs["nested_rename"])),
        ("edges_keep_retained", lambda w: run_edges_keep_probe(w, docs["linear_row"])),
        ("old_removed_repeats_key", lambda w: run_old_removed_repeats_probe(w, docs["old_removed_repeats"])),
    ]

    total_b_eq = total_b = total_t_eq = total_t = 0
    all_diffs = []
    report_data = {}

    for cname, fn in cases:
        print(f"=== Item 2: {cname} ===")
        rm = fn("main")
        rt = fn("trial")
        be, bp, te, ts, diffs = compare_pair(cname, rm, rt)
        total_b_eq += be
        total_b += bp
        total_t_eq += te
        total_t += ts
        all_diffs.extend(diffs)
        print(f"  bytes {be}/{bp} equal, text stages {te}/{ts} equal")
        if cname == "old_removed_repeats_key":
            print(f"  on_open status  : {rt['on_open']['status']!r}")
            print(f"  saved bytes len : main={len(rm['saved_bytes'])}B trial={len(rt['saved_bytes'])}B")
            print(f"  has removed_repeats after save: {b'removed_repeats' in rt['saved_bytes']}")
            print(f"  has removed_owners after save : {b'removed_owners' in rt['saved_bytes']}")
        elif cname == "edges_keep_retained":
            print(f"  before_edges picked: {rt['before_edges']['picked_lines']}")
            print(f"  after_finish picked: {rt['after_finish']['picked_lines']}")
            j = json.loads(rt["after_finish_bytes"])
            ch = next(i for i in j["items"] if i["name"] == "Chamfer 1")
            print(f"  stored pick_names after Finish: {[p['description'] for p in ch['pick_names']]}")
        elif cname == "nested_rename_and_owner_rm":
            print(f"  after_mirror_rm build_state: {rt['after_mirror_rm']['build_state']!r}")
            print(f"  after_hole_rm   build_state: {rt['after_hole_rm']['build_state']!r}")
        for d in diffs:
            print("  DIFF:", d)
        report_data[cname] = {
            "bytes_equal": be, "bytes_total": bp,
            "texts_equal": te, "texts_total": ts,
            "diffs": diffs,
        }

    print(f"\nITEM 2 TOTAL: {len(cases)} paired documents; bytes {total_b_eq}/{total_b} equal; text stages {total_t_eq}/{total_t} equal; diffs={len(all_diffs)}")
    (REPORT_DIR / "item2_results.json").write_text(json.dumps(report_data, indent=2))
    sys.exit(0 if not all_diffs else 1)


if __name__ == "__main__":
    main()
