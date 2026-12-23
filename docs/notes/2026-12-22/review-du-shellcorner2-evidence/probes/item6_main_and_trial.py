#!/usr/bin/env python3
"""Item 6 Phase 1: Make saved files in main's hidden window by clicking (cases 1, 2, 3)."""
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

    def full_texts(self):
        """Read full untruncated static_text / text_field values via json=1."""
        raw = self.rc("ui", "json=1")
        data = json.loads(raw)
        texts = []
        def walk(n):
            if isinstance(n, dict):
                role = n.get("role", "")
                name = n.get("name", "")
                val = n.get("value", "")
                rect = n.get("rect")
                if role in ("static_text", "text_field", "button") and (name or val):
                    texts.append((role, name, val, rect))
                for c in n.get("children", []):
                    walk(c)
            elif isinstance(n, list):
                for c in n:
                    walk(c)
        walk(data)
        return texts

    def status_text(self):
        # Status bar is at y ~ 785..805, x < 200
        for role, name, val, rect in self.full_texts():
            if role == "static_text" and rect and rect[1] >= 780 and rect[0] < 200:
                return name or val
        return ""

    def props_texts(self):
        out = []
        for role, name, val, rect in self.full_texts():
            if rect and rect[0] >= 1070 and role in ("static_text", "text_field"):
                out.append(f"{role}:{name}={val}" if val else f"{role}:{name}")
        return out

    def press(self, name):
        r = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in r, (name, r)

    def rect(self, name, role="button"):
        t = self.rc("ui", "find", f'q=role={role} name="{name}"') if name else self.rc("ui", "find", "role=" + role)
        m = re.search(r" (\d+),(\d+) (\d+)x(\d+)", t)
        assert m, (name, t)
        return tuple(map(int, m.groups()))

    def click(self, x, y, shift=0):
        for k in ["move", "click"]:
            self.rc("mouse", "k=" + k, f"x={round(x)}", f"y={round(y)}", f"shift={shift}", "wait=1")

    def drag(self, x0, y0, x1, y1, b=0):
        self.rc("mouse", "k=move", f"x={round(x0)}", f"y={round(y0)}", "wait=1")
        self.rc("mouse", "k=down", f"x={round(x0)}", f"y={round(y0)}", f"b={b}", "wait=1")
        self.rc("mouse", "k=move", f"x={round(x1)}", f"y={round(y1)}", f"b={b}", "wait=1")
        self.rc("mouse", "k=up", f"x={round(x1)}", f"y={round(y1)}", f"b={b}", "wait=1")

    def screen_front(self, x_w, y_w, size=(40., 40., 10.), centre=(20., 20., 5.)):
        self.press("Front")
        self.press("Fit")
        x, y, w, h = self.rect(None, "canvas")
        half = min(math.atan(math.tan(math.radians(16)) * w / h), math.radians(16))
        scale = h * math.sin(half) / (1.08 * math.tan(math.radians(16)) * math.hypot(*size))
        return x + w / 2 + (x_w - centre[0]) * scale, y + h / 2 - (y_w - centre[1]) * scale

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
        time.sleep(0.2)
        return self.props_texts()

    def close(self):
        if self.p.poll() is None:
            self.rc("quit")
            self.p.wait(timeout=HANG)
        self.log.close()
        return self.p.returncode

# ---- CASE 1: Floor Sketch + Floor Hole ----
print("=== CASE 1: Floor Sketch + Floor Hole on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c1_main", CASE0)
try:
    w.wait_settled("Shell 1")
    w.press("Select")
    px, py = w.screen_front(30.0, 30.0)
    w.click(px, py)
    print("Floor pick status:", w.status_text(), flush=True)
    w.press("Sketch on Face")
    print("After Sketch on Face:", w.status_text(), flush=True)
    # Draw a Circle in Sketch 2 on the floor
    w.press("Circle")
    # Click center and radius point on canvas
    cx, cy = w.rect(None, "canvas")[0] + 450, w.rect(None, "canvas")[1] + 250
    w.click(cx, cy)
    w.click(cx + 25, cy)
    w.press("Finish Sketch")
    print("After Finish Sketch:", w.status_text(), flush=True)
    # Now pick floor again and add Hole
    w.press("Select")
    px, py = w.screen_front(30.0, 30.0)
    w.click(px, py)
    w.press("Hole")
    props = w.wait_settled("Hole 2")
    print("Hole 2 status:", w.status_text(), flush=True)
    print("Hole 2 props:", props, flush=True)
    w.press("Save")
    w.wait(lambda: "Hole 2" in w.part.read_text(), "save case1")
    shutil.copyfile(w.part, BASE / "case1_floor_main.solid.unchecked")
finally:
    print("c1_main quit:", w.close(), flush=True)

# ---- CASE 2: Fillet on cavity edge beside the corner ----
print("\n=== CASE 2: Fillet on cavity edge beside corner on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c2_main", CASE0)
try:
    w.wait_settled("Shell 1")
    w.press("Select")
    # In Iso view, cavity inner edge x=18 (y in [2,20], z=2) is clearly visible; let's probe around it or Front view!
    # In Front view, the edge (18, 10, 2) is directly visible at (x_w=18, y_w=10)!
    px, py = w.screen_front(18.0, 10.0)
    w.click(px, py)
    st = w.status_text()
    print("Front (18,10) pick status:", st, flush=True)
    if "edge" not in st.lower():
        # Try small offset around (18, 10)
        for dx, dy in [(0,0), (-1,0), (1,0), (-2,0), (2,0), (0,2), (0,-2)]:
            w.click(px + dx, py + dy)
            st = w.status_text()
            if "edge" in st.lower():
                print(f"  hit edge at offset ({dx},{dy}): {st}", flush=True)
                break
    w.press("Fillet")
    time.sleep(0.5)
    print("After Fillet status:", w.status_text(), flush=True)
    if 'button "Fillet 1"' in w.ui():
        props = w.wait_settled("Fillet 1")
        print("Fillet 1 props:", props, flush=True)
        w.press("Save")
        w.wait(lambda: "Fillet 1" in w.part.read_text(), "save case2")
        shutil.copyfile(w.part, BASE / "case2_fillet_beside_main.solid.unchecked")
    else:
        # Maybe radius 2 is too big for 2 mm wall; check! Wait: default Fillet radius is 2 mm!
        print("No Fillet 1 button; UI status:", w.status_text(), flush=True)
finally:
    print("c2_main quit:", w.close(), flush=True)

# ---- CASE 3: Commands on the rounded strip face and its edges ----
print("\n=== CASE 3: Rounded strip face and its edges on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c3_main", CASE0)
try:
    w.wait_settled("Shell 1")
    w.press("Select")
    w.press("Iso")
    w.press("Fit")
    # Zoom in right on the rounded corner around (620, 455) in iso.png!
    w.rc("mouse", "k=scroll", "x=620", "y=455", "dy=-800", "dx=0", "wait=1")
    w.rc("grab", "out=" + str(BASE / "c3_main/zoom_strip.png"))
    # Scan a small grid around the strip in Iso zoomed view to find the round face and its edges!
    found_face = None
    found_edges = []
    # Find canvas center
    cx0, cy0, cw, ch = w.rect(None, "canvas")
    # Grid around center (620, 455)
    for gy in range(420, 500, 10):
        for gx in range(580, 680, 10):
            w.click(gx, gy)
            st = w.status_text()
            if ("cylind" in st.lower() or "round" in st.lower() or "radius 2" in st.lower() or "r 2" in st.lower() or "strip" in st.lower() or "selected" in st.lower()):
                if "edge" in st.lower() and len(found_edges) < 5:
                    found_edges.append((gx, gy, st))
                elif "face" in st.lower() and ("cylind" in st.lower() or "round" in st.lower() or "r=2" in st.lower() or "radius 2" in st.lower() or "curved" in st.lower() or "selected face" in st.lower()):
                    if found_face is None and "flat" not in st.lower():
                        found_face = (gx, gy, st)
                print(f"  ({gx},{gy}) -> {st}", flush=True)
    print("Found face:", found_face, flush=True)
    print("Found edges:", found_edges, flush=True)
finally:
    print("c3_main quit:", w.close(), flush=True)
