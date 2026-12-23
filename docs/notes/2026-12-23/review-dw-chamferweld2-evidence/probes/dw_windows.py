"""Review DW Item 10 hidden-window check on trial and base:
Plate with a V-notch 2 mm from an edge (at x in [5,35] so Right plane mirror is clear),
Chamfer of 1.999955 made by clicking and typing, then Mirror keeping original,
Properties (volume, area, centre, mass), Save, Reopen, Undo and Redo,
cleanly ended via `solid-remote <pid> quit`.
"""
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HANG_SECONDS = 120
root = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
data_dir = out / "data"
lock_dir = out / "locks"
data_dir.mkdir(exist_ok=True)
lock_dir.mkdir(exist_ok=True)

app = root / "target/release/solid"
remote = root / "target/release/solid-remote"
doc_path = out / "vnotch.solid.unchecked"

# Plate with V-notch 2 mm from edge (5,0,0)-(35,0,0), extruded Z by 20, density 1.0 g/cm^3
# Stock volume = (30*6 - 0.5*30*4)*20 = 2400 mm^3
doc_data = {
    "format": "solid-document",
    "version": 3,
    "units": "mm",
    "next_id": 3,
    "items": [
        {
            "id": 1,
            "name": "Sketch 1",
            "sketch": {
                "plane": "xy",
                "outlines": [
                    {
                        "id": 1,
                        "type": "path",
                        "start": [5.0, 0.0],
                        "segments": [
                            {"type": "line", "to": [35.0, 0.0]},
                            {"type": "line", "to": [35.0, 6.0]},
                            {"type": "line", "to": [20.0, 2.0]},
                            {"type": "line", "to": [5.0, 6.0]},
                            {"type": "line", "to": [5.0, 0.0]},
                        ],
                    }
                ],
            },
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0],
            "color": [138, 160, 186],
            "visible": True,
        },
        {
            "id": 2,
            "name": "Extrude 1",
            "extrude": {"sketch": 1, "height": 20.0, "both": False},
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0],
            "color": [204, 176, 136],
            "density": 1.0,
            "visible": True,
        },
    ],
}
doc_path.write_text(json.dumps(doc_data, indent=2))

env = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS="1",
    MAKEPAD_WINDOW="1320x900@1",
    SOLID_DATA_DIR=str(data_dir),
    SOLID_LOCK_DIR=str(lock_dir),
)


def wait_until(fn, pred, desc, max_turns=2000):
    deadline = time.monotonic() + HANG_SECONDS
    for _ in range(max_turns):
        val = fn()
        if pred(val):
            return val
        if time.monotonic() >= deadline:
            raise AssertionError(f"timeout waiting for {desc}: {val}")
        time.sleep(0.06)
    raise AssertionError(f"max turns waiting for {desc}")


class Win:
    def __init__(self, proc):
        self.proc = proc

    def remote(self, *args):
        return subprocess.run(
            [str(remote), str(self.proc.pid), *args],
            text=True,
            capture_output=True,
            timeout=HANG_SECONDS,
        )

    def rc(self, *args):
        r = self.remote(*args)
        assert r.returncode == 0, (args, r.returncode, r.stdout, r.stderr)
        assert "Refused" not in r.stdout, (args, r.stdout)
        return r.stdout

    def ui(self):
        return self.rc("ui")

    def ui_json(self):
        return json.loads(self.rc("ui", "json=1"))

    def expect(self, text):
        return wait_until(self.ui, lambda t: text in t, text)

    def press(self, name, role="button", action="press"):
        self.expect(f'{role} "{name}"')
        out_s = self.rc("ui", "act", f'q=role={role} name="{name}"', action, "wait=1")
        assert "handled:" in out_s, (name, out_s)

    def key(self, c, mod=None):
        args = ["key", f"c={c}"]
        if mod:
            args.append(f"m={mod}")
        args.append("wait=1")
        self.rc(*args)

    def select(self, name):
        self.press(name)
        self.expect(f'text_field ="{name}"')

    def find_nodes(self, role):
        raw = self.rc("ui", "find", f"role={role}", "json=1")
        data = json.loads(raw)
        found = []
        stack = [data]
        for _ in range(5000):
            if not stack:
                break
            x = stack.pop()
            if isinstance(x, dict):
                if "id" in x and str(x.get("role", "")).lower().replace("_", "") == role.replace("_", ""):
                    found.append(x)
                for v in reversed(list(x.values())):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
            elif isinstance(x, list):
                for v in reversed(x):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
        return found, raw

    def type_field_by_index(self, index, text):
        # Full json=1 readback before Return (N-364)
        matches, raw = self.find_nodes("text_field")
        assert len(matches) > index, (index, raw[:500])
        node = matches[index]
        nid = node["id"]
        cur = node.get("value") if node.get("value") is not None else (node.get("text") or "")
        out_s = self.rc("ui", "type", f"node={nid}", f"t={text}", "from=0", f"to={len(cur)}")
        assert "handled:" in out_s, (nid, text, out_s)
        matches2, _ = self.find_nodes("text_field")
        got = matches2[index].get("value") if matches2[index].get("value") is not None else (matches2[index].get("text") or "")
        assert got == text, f"field readback mismatch: got {got!r}, want {text!r}"
        self.key("ReturnKey")

    def static_texts(self):
        data = self.ui_json()
        texts = []
        stack = [data]
        for _ in range(5000):
            if not stack:
                break
            x = stack.pop()
            if isinstance(x, dict):
                r = str(x.get("role", "")).lower()
                if r in ("static_text", "statictext", "label"):
                    for k in ("name", "value", "text", "label"):
                        v = x.get(k)
                        if isinstance(v, str) and v:
                            texts.append(v)
                for v in reversed(list(x.values())):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
            elif isinstance(x, list):
                for v in reversed(x):
                    if isinstance(v, (dict, list)):
                        stack.append(v)
        return texts

    def wait_settled(self, expect_sub=None, pred_fn=None):
        def ok(texts):
            joined = "\n".join(texts)
            if "checking exact geometry" in joined or "building" in joined.lower():
                return False
            if "volume " not in joined or "area " not in joined:
                return False
            if expect_sub and expect_sub not in joined:
                return False
            if pred_fn and not pred_fn(joined):
                return False
            return True

        return wait_until(self.static_texts, ok, f"settled properties ({expect_sub})")

    def pick_bottom_front_edge(self):
        # Plate is x in [5,35], y in [0,6], z in [0,20].
        # Edge (5,0,0)-(35,0,0) lies between bottom face (z=0) and front face (y=0, Line 1).
        # In Front view or Bottom view or Back/Iso view: let's use Bottom view (looking along +Y at y=0 face),
        # where X is horizontal and Z is vertical; edge (5,0,0)-(35,0,0) is the horizontal edge at z=0!
        self.press("Select")
        self.press("Bottom")
        self.key("KeyF")
        canvas = self.rc("ui", "find", "role=canvas")
        m = re.search(r"(\d+),(\d+) (\d+)x(\d+)", canvas)
        assert m, canvas
        x, y, w, h = map(float, m.groups())
        cx, cy = round(x + w / 2), round(y + h / 2)
        # Scan vertically along cx (in bounded steps) to hit the horizontal edge between bottom & Line 1
        # Plate Z height is 20, X width is 30, Y depth is 6.
        for frac in [0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, -0.15, -0.2, -0.25, -0.3, -0.35, -0.4, -0.45]:
            for off in range(-30, 31, 3):
                py = round(cy + frac * h) + off
                if py < y + 10 or py > y + h - 10:
                    continue
                self.rc("mouse", "k=move", f"x={cx}", f"y={py}", "wait=1")
                self.rc("mouse", "k=click", f"x={cx}", f"y={py}", "wait=1")
                tree = self.ui()
                if "Selected: 1 edge" in tree and "Line 1" in tree and any(w in tree.lower() for w in ("bottom", "top", "start", "end")):
                    return (cx, py, tree)
        # Fallback: scan a coarse vertical sweep at cx every 4 px from top to bottom of canvas
        for py in range(round(y + 40), round(y + h - 40), 4):
            self.rc("mouse", "k=move", f"x={cx}", f"y={py}", "wait=1")
            self.rc("mouse", "k=click", f"x={cx}", f"y={py}", "wait=1")
            tree = self.ui()
            if "Selected: 1 edge" in tree and "Line 1" in tree:
                if any(w in tree.lower() for w in ("bottom", "top", "start", "end")):
                    return (cx, py, tree)
        raise AssertionError("Could not pick bottom edge (5,0,0)-(35,0,0) in Bottom view")


def extract_props(texts):
    keep = []
    seen = set()
    for t in texts:
        if t not in seen and any(k in t for k in ("volume ", "area ", "centre ", "Mass", "mass ", "about ")):
            seen.add(t)
            keep.append(t)
    return keep


def run_window(log_name, fn):
    log_path = out / log_name
    with log_path.open("w") as sink:
        proc = subprocess.Popen(
            [str(app), "--remote", str(doc_path)],
            env=env,
            stdout=sink,
            stderr=sink,
        )
        w = Win(proc)
        try:
            def ready():
                if proc.poll() is not None:
                    raise AssertionError(f"app exited early with {proc.returncode}")
                return w.remote("ui")

            wait_until(ready, lambda r: r.returncode == 0 and 'button "Select"' in r.stdout, "window ready")
            return fn(w, proc.pid)
        finally:
            if proc.poll() is None:
                r = w.remote("quit")
                print(f"{log_name} quit_rc={r.returncode} stdout={r.stdout.strip()} pid={proc.pid}", file=sys.stderr)
                proc.wait(timeout=HANG_SECONDS)
            print(f"{log_name} process_exit={proc.returncode} pid={proc.pid}", file=sys.stderr)
            assert proc.returncode == 0, f"non-zero exit: {proc.returncode}"


results = {}

def session1(w, pid):
    results["session1_pid"] = pid
    w.select("Extrude 1")
    base_texts = w.wait_settled("2400")
    results["base"] = extract_props(base_texts)

    px, py, sel_tree = w.pick_bottom_front_edge()
    results["edge_click"] = [px, py]
    w.press("Chamfer")
    w.select("Chamfer 1")
    w.wait_settled("mm3")

    # Set Size = 1.2 first (unambiguous observable 2378.4 mm3) so transition to 1.999955 and Undo are crisp
    w.type_field_by_index(1, "1.2")
    w.wait_settled("2378.")

    # Type Size = 1.999955 (field index 1)
    is_welded = lambda j: ("2339." in j or "2340" in j) and "2378." not in j
    is_mir_welded = lambda j: ("4679." in j or "4680" in j)
    w.type_field_by_index(1, "1.999955")
    t_ch = w.wait_settled(pred_fn=is_welded)
    results["chamfer_1.999955"] = extract_props(t_ch)

    # Mirror keeping original across Right plane (x=0, clear of x in [5, 35])
    w.press("Mirror")
    w.press("Right plane")
    w.select("Mirror 1")
    t_mir = w.wait_settled(pred_fn=is_mir_welded)
    results["mirror_1.999955"] = extract_props(t_mir)

    # Save document (already has path vnotch.solid.unchecked)
    before_mtime = doc_path.stat().st_mtime_ns
    w.press("Save")
    wait_until(lambda: (doc_path.stat().st_mtime_ns, doc_path.read_text()), lambda x: x[0] > before_mtime and "Mirror 1" in x[1], "saved file with Mirror 1")
    results["saved_bytes"] = doc_path.stat().st_size

    # Undo (removes Mirror 1 -> back to Chamfer 1 at 1.999955)
    w.press("Undo")
    w.select("Chamfer 1")
    t_undo1 = w.wait_settled(pred_fn=is_welded)
    results["undo_to_chamfer"] = extract_props(t_undo1)

    # Undo again (reverts Size 1.999955 -> Size 1.2 -> 2378.4 mm3)
    w.press("Undo")
    w.select("Chamfer 1")
    t_undo2 = w.wait_settled("2378.")
    results["undo_to_size1.2"] = extract_props(t_undo2)

    # Redo back to 1.999955
    w.press("Redo")
    w.select("Chamfer 1")
    t_redo1 = w.wait_settled(pred_fn=is_welded)
    results["redo_to_1.999955"] = extract_props(t_redo1)

    # Redo Mirror 1
    w.press("Redo")
    w.select("Mirror 1")
    t_redo2 = w.wait_settled(pred_fn=is_mir_welded)
    results["redo_to_mirror"] = extract_props(t_redo2)

    # Save again so saved file has Mirror 1 at 1.999955 (already saved above; verify Mirror 1 on disk)
    assert "Mirror 1" in doc_path.read_text() and "1.999955" in doc_path.read_text(), "saved file missing Mirror 1 or 1.999955"

run_window("app1.log", session1)

def session2(w, pid):
    results["session2_pid"] = pid
    w.select("Mirror 1")
    t_mir = w.wait_settled(pred_fn=lambda j: ("4679." in j or "4680" in j))
    results["reopen_mirror"] = extract_props(t_mir)

    w.select("Chamfer 1")
    t_ch = w.wait_settled(pred_fn=lambda j: ("2339." in j or "2340" in j) and "2385" not in j)
    results["reopen_chamfer"] = extract_props(t_ch)

run_window("app2.log", session2)

(out / "results.json").write_text(json.dumps(results, indent=2))
print(json.dumps(results, indent=2))
