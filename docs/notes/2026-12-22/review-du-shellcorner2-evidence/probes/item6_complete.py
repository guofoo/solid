#!/usr/bin/env python3
"""Item 6: Make saved files in main's hidden window by clicking (cases 2, 3, 4a, 4b)."""
import json, math, os, re, shutil, subprocess, sys, time
from pathlib import Path

MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/item6")
CASE0 = BASE / "case0_shell_main.solid.unchecked"
HANG = int((MAIN_ROOT / "tools/gate/hang-seconds").read_text().split()[0])

class Win:
    def __init__(self, root: Path, out: Path, src_file: Path):
        self.root = root
        self.out = out
        self.app = root / "target/release/solid"
        self.remote = root / "target/release/solid-remote"
        out.mkdir(parents=True, exist_ok=True)
        for d in ("data", "locks"):
            (out / d).mkdir(exist_ok=True)
        self.part = out / "part.solid"
        shutil.copyfile(src_file, self.part)
        self.log = (out / "app.log").open("w")
        env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
                   SOLID_DATA_DIR=str(out / "data"), SOLID_LOCK_DIR=str(out / "locks"))
        self.p = subprocess.Popen([str(self.app), "--remote", str(self.part)], env=env, stdout=self.log, stderr=self.log)
        self.wait(lambda: subprocess.run([str(self.remote), str(self.p.pid), "ui", "find", "role=canvas"],
                                         capture_output=True, timeout=HANG).stdout.startswith(b"#"), "window")

    def rc(self, *args):
        r = subprocess.run([str(self.remote), str(self.p.pid), *args], text=True, capture_output=True, timeout=HANG)
        r.check_returncode()
        return r.stdout

    def wait(self, fn, what):
        end = time.monotonic() + HANG
        while time.monotonic() < end:
            v = fn()
            if v:
                return v
            time.sleep(0.1)
        raise AssertionError("waited for " + what)

    def ui(self):
        return self.rc("ui")

    def ui_json(self):
        return json.loads(self.rc("ui", "json=1"))

    def all_nodes(self):
        data = self.ui_json()
        out = []
        def walk(n):
            if isinstance(n, dict):
                out.append(n)
                for c in n.get("children", []) or []:
                    walk(c)
                if "tree" in n and isinstance(n["tree"], dict):
                    walk(n["tree"])
            elif isinstance(n, list):
                for c in n:
                    walk(c)
        walk(data)
        return out

    def status_text(self):
        # Find static_text near bottom-left (y >= 780, x < 200)
        for n in self.all_nodes():
            b = n.get("bounds") or n.get("rect")
            if n.get("role") == "static_text" and b:
                x = b[0] if isinstance(b, list) else b.get("x", 9999)
                y = b[1] if isinstance(b, list) else b.get("y", 0)
                if y >= 780 and x < 200:
                    return n.get("name") or n.get("value") or n.get("text") or ""
        # Fallback: parse compact ui line at y >= 780
        for line in self.ui().splitlines():
            m = re.search(r'static_text "([^"]*)" (\d+),(\d+)', line)
            if m and int(m.group(3)) >= 780 and int(m.group(2)) < 200:
                return m.group(1)
        return ""

    def props_lines(self):
        res = []
        for n in self.all_nodes():
            b = n.get("bounds") or n.get("rect")
            if b:
                x = b[0] if isinstance(b, list) else b.get("x", 0)
                if x >= 1070 and n.get("role") in ("static_text", "text_field"):
                    t = n.get("name") or n.get("value") or n.get("text") or ""
                    v = n.get("value") or ""
                    if t or v:
                        res.append(f"{n['role']}: {t}" + (f" [={v}]" if v and v != t else ""))
        return res

    def press(self, name):
        r = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in r, (name, r)

    def try_press(self, name):
        r = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        return "handled:" in r

    def click(self, x, y, shift=0):
        for k in ["move", "click"]:
            self.rc("mouse", "k=" + k, f"x={round(x)}", f"y={round(y)}", f"shift={shift}", "wait=1")

    def wait_settled(self, row_name=None):
        if row_name:
            self.wait(lambda: f'button "{row_name}"' in self.ui(), row_name)
            self.press(row_name)
        def ok():
            t = self.ui()
            if "checking exact geometry" in t or "Building" in t:
                return False
            return True
        self.wait(ok, "settled")
        time.sleep(0.25)
        return self.props_lines()

    def zoom_corner_iso(self):
        self.press("Select")
        self.press("Iso")
        self.press("Fit")
        self.rc("mouse", "k=scroll", "x=620", "y=455", "dy=-800", "dx=0", "wait=1")

    def close(self):
        if self.p.poll() is None:
            self.rc("quit")
            self.p.wait(timeout=HANG)
        self.log.close()
        return self.p.returncode

# First inspect json schema once and do Case 2 + Case 3
print("=== CASE 2 & 3 on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c23_main", CASE0)
try:
    w.wait_settled("Shell 1")
    # Save one json dump for debugging
    (BASE / "c23_main/ui.json").write_text(w.rc("ui", "json=1"))
    w.zoom_corner_iso()

    # Probe rounded strip face at (665, 395)
    w.click(665, 395)
    print("Click strip face (665,395):", w.status_text(), flush=True)
    for cmd in ["Sketch on Face", "Hole", "Plane", "Shell"]:
        w.click(665, 395)
        w.press(cmd)
        time.sleep(0.3)
        print(f"  strip face + {cmd} => status: {w.status_text()}", flush=True)
        # Cancel plane pick if it opened
        w.rc("key", "c=Escape", "wait=1")

    # Probe edges around the strip & beside the corner
    test_pts = [
        ("rim_edge_beside_x18", 553, 550),
        ("rim_edge_beside_y22", 750, 535),
        ("strip_front_arc", 580, 444),
        ("strip_front_arc2", 570, 444),
        ("strip_seam_right", 690, 398),
        ("strip_seam_left", 665, 385),
        ("strip_back_arc", 768, 348),
    ]
    for label, gx, gy in test_pts:
        w.click(gx, gy)
        print(f"  pick {label} ({gx},{gy}) => {w.status_text()}", flush=True)

    # Try Chamfer and Fillet on rim edge beside corner (553, 550)
    w.click(553, 550)
    w.press("Fillet")
    time.sleep(0.5)
    print("After Fillet on (553,550):", w.status_text(), flush=True)
    if 'button "Fillet 1"' in w.ui():
        print("Fillet 1 props:", w.wait_settled("Fillet 1"), flush=True)
        w.press("Save")
        w.wait(lambda: "Fillet 1" in w.part.read_text(), "save fillet beside")
        shutil.copyfile(w.part, BASE / "case2_fillet_beside_main.solid.unchecked")
        w.press("Undo")
        w.wait_settled("Shell 1")
    else:
        # Try Chamfer too
        w.click(553, 550)
        w.press("Chamfer")
        time.sleep(0.5)
        print("After Chamfer on (553,550):", w.status_text(), flush=True)
        if 'button "Chamfer 1"' in w.ui():
            print("Chamfer 1 props:", w.wait_settled("Chamfer 1"), flush=True)
            w.press("Save")
            w.wait(lambda: "Chamfer 1" in w.part.read_text(), "save chamfer beside")
            shutil.copyfile(w.part, BASE / "case2_chamfer_beside_main.solid.unchecked")
            w.press("Undo")
            w.wait_settled("Shell 1")

    # Try Fillet and Chamfer on strip front arc (580, 444) / (570, 444) / (768, 348)
    for label, gx, gy in [("strip_front_arc", 580, 444), ("strip_front_arc2", 570, 444), ("strip_back_arc", 768, 348), ("strip_seam_right", 690, 398)]:
        w.click(gx, gy)
        st = w.status_text()
        if "edge" not in st.lower():
            continue
        for tool, row in [("Fillet", "Fillet 1"), ("Chamfer", "Chamfer 1")]:
            w.click(gx, gy)
            w.press(tool)
            time.sleep(0.5)
            st2 = w.status_text()
            print(f"  {label} + {tool} => {st2}", flush=True)
            if f'button "{row}"' in w.ui():
                props = w.wait_settled(row)
                print(f"    {row} props:", props, flush=True)
                w.press("Save")
                w.wait(lambda: row in w.part.read_text(), f"save {label}_{tool}")
                shutil.copyfile(w.part, BASE / f"case3_{label}_{tool.lower()}_main.solid.unchecked")
                w.press("Undo")
                w.wait_settled("Shell 1")
finally:
    print("c23_main quit:", w.close(), flush=True)
