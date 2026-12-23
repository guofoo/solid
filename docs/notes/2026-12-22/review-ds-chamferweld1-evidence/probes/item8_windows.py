"""Item 8 hidden-window check on trial and main:
200 mm upright with a 1.5 mm face, Chamfer 1.49999 and 1.50001 made by clicking
and typing the Size, reading Properties (volume, area, centre, mass) before and
after a Mirror, cleanly ended via `solid-remote <pid> quit`.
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
doc_path = out / "upright.solid.unchecked"

# 200 mm upright with a 1.5 mm face (engineer's 90° stock: h=200, l=20, w=1.5), steel 7.85 g/cm^3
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
                        "start": [0.0, 0.0],
                        "segments": [
                            {"type": "line", "to": [20.0, 0.0]},
                            {"type": "line", "to": [20.0, 1.5]},
                            {"type": "line", "to": [16.0, 10.0]},
                            {"type": "line", "to": [0.0, 10.0]},
                            {"type": "line", "to": [0.0, 0.0]},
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
            "extrude": {"sketch": 1, "height": 200.0, "both": False},
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0],
            "color": [204, 176, 136],
            "density": 7.85,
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

    def key(self, c):
        self.rc("key", f"c={c}", "wait=1")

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
        # Use json=1 to read full text and verify before pressing Return (N-364)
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
        # Traverse whole ui json=1 for all static_text strings (no truncation!)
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

    def wait_settled(self, expect_sub=None):
        def ok(texts):
            joined = "\n".join(texts)
            if "checking exact geometry" in joined or "building" in joined.lower():
                return False
            if "volume " not in joined or "area " not in joined:
                return False
            if expect_sub and expect_sub not in joined:
                return False
            return True

        return wait_until(self.static_texts, ok, f"settled properties ({expect_sub})")

    def pick_target_edge(self):
        # Switch to Bottom view (looking from -Y at y=0 face), fit view, then click edge (20, 0, 100)
        self.press("Select")
        self.press("Bottom")
        self.key("KeyF")
        canvas = self.rc("ui", "find", "role=canvas")
        m = re.search(r"(\d+),(\d+) (\d+)x(\d+)", canvas)
        assert m, canvas
        x, y, w, h = map(float, m.groups())
        # Upright is x in [0,20], y in [0,10], z in [0,200]; centre (10, 5, 100).
        # Dimensions = (20, 10, 200). In Bottom view (+X right or left, Z vertical).
        t = math.tan(math.radians(16))
        half = min(math.atan(t * w / h), math.radians(16))
        depth = 1.08 * math.hypot(20.0, 10.0, 200.0) / 2.0 / math.sin(half) - 5.0
        pixel = h / (2.0 * t * depth)
        # Edge (20, 0, 100) is at dx = +10 (or -10 depending on Bottom camera +X), dz = 0.
        # Try predicted +10*pixel and small offsets around it (bounded loop!).
        dx_est = round(10.0 * pixel)
        cx, cy = round(x + w / 2), round(y + h / 2)
        candidates = []
        for sign in (1, -1):
            for off in (0, -2, 2, -4, 4, -6, 6):
                candidates.append((cx + sign * dx_est + off, cy))
        for px, py in candidates:
            self.rc("mouse", "k=move", f"x={px}", f"y={py}", "wait=1")
            self.rc("mouse", "k=click", f"x={px}", f"y={py}", "wait=1")
            tree = self.ui()
            if "Selected: 1 edge" in tree and "Line 1" in tree and "Line 2" in tree:
                return (px, py, tree)
        raise AssertionError("Could not pick edge (20,0,100) [Line 1 / Line 2] in Bottom view")


log_path = out / "app.log"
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

        # Select Extrude 1 and confirm base volume 36600 mm3
        w.select("Extrude 1")
        base_texts = w.wait_settled("36600")

        # Click edge (20, 0, 100) and press Chamfer
        px, py, _ = w.pick_target_edge()
        w.press("Chamfer")
        w.select("Chamfer 1")
        # Wait for default chamfer to settle before editing Size
        w.wait_settled("mm3")

        # Field 0 is the item name ("Chamfer 1"), Field 1 is Size (default "1" or "2")
        size_idx = 1

        def extract_props(texts):
            keep = []
            seen = set()
            for t in texts:
                if t not in seen and any(k in t for k in ("volume ", "area ", "centre ", "Mass", "mass ", "about ")):
                    seen.add(t)
                    keep.append(t)
            return keep

        results = {"pid": proc.pid, "edge_click": [px, py], "base": extract_props(base_texts)}

        # Step 1: Type Size = 1.49999
        w.type_field_by_index(size_idx, "1.49999")
        t_149999 = w.wait_settled("3637")
        results["chamfer_1.49999"] = extract_props(t_149999)

        # Step 2: Press Mirror -> Right plane (x=0, keeps original by default)
        w.press("Mirror")
        w.press("Right plane")
        w.select("Mirror 1")
        t_mir_149999 = w.wait_settled("727")
        results["mirror_1.49999"] = extract_props(t_mir_149999)

        # Step 3: Select Chamfer 1, transition through 1.0 (observable 36500) then 1.50001 (observable 3637*)
        w.select("Chamfer 1")
        w.wait_settled("3637")
        w.type_field_by_index(size_idx, "1.0")
        w.wait_settled("36500")
        w.select("Mirror 1")
        w.wait_settled("73000")
        w.select("Chamfer 1")
        w.wait_settled("36500")
        w.type_field_by_index(size_idx, "1.50001")
        t_150001 = w.wait_settled("3637")
        results["chamfer_1.50001"] = extract_props(t_150001)

        # Step 4: Select Mirror 1 at 1.50001
        w.select("Mirror 1")
        t_mir_150001 = w.wait_settled("727")
        results["mirror_1.50001"] = extract_props(t_mir_150001)

        (out / "results.json").write_text(json.dumps(results, indent=2))
        print(json.dumps(results, indent=2))
    finally:
        if proc.poll() is None:
            r = w.remote("quit")
            print(f"quit_rc={r.returncode} stdout={r.stdout.strip()}", file=sys.stderr)
            proc.wait(timeout=HANG_SECONDS)
        print(f"process_exit={proc.returncode} pid={proc.pid}", file=sys.stderr)
        assert proc.returncode == 0, f"non-zero exit: {proc.returncode}"
