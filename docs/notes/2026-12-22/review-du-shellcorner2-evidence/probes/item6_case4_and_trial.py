#!/usr/bin/env python3
"""Item 6: Cases 4a/4b in main's hidden window + opening ALL saved files in trial's hidden window + repair + Save diff."""
import json, math, os, re, shutil, subprocess, sys, time
from pathlib import Path

MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/item6")
CASE0 = BASE / "case0_shell_main.solid.unchecked"
HANG = int((MAIN_ROOT / "tools/gate/hang-seconds").read_text().split()[0])

class Win:
    def __init__(self, root: Path, out: Path, src_file: Path):
        self.root = root
        self.out = out
        self.app = root / "target/release/solid"
        self.remote = root / "target/release/solid-remote"
        if out.exists():
            shutil.rmtree(out)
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

    def nodes(self):
        d = json.loads(self.rc("ui", "json=1"))
        return d["trees"][0]["nodes"]

    def status_text(self):
        for n in self.nodes():
            b = n.get("bounds") or [0, 0, 0, 0]
            if n.get("role") == "static_text" and b[1] >= 780 and b[0] < 200 and b[2] > 0:
                return n.get("text") or n.get("name") or ""
        return ""

    def tree_rows(self):
        rows = []
        for n in self.nodes():
            b = n.get("bounds") or [0, 0, 0, 0]
            if b[2] > 0 and b[0] < 230 and 170 <= b[1] <= 740 and n.get("role") in ("button", "static_text"):
                rows.append((b[1], n["role"], n.get("text") or n.get("name") or ""))
        rows.sort()
        return [f"{r}:{t}" for _, r, t in rows]

    def props_lines(self):
        res = []
        for n in self.nodes():
            b = n.get("bounds") or [0, 0, 0, 0]
            if b[2] > 0 and b[0] >= 1070 and n.get("role") in ("static_text", "text_field", "button"):
                t = n.get("text") or n.get("name") or ""
                v = n.get("value") or ""
                if t or v:
                    res.append((b[1], f"{n['role']}: {t}" + (f" [={v}]" if v and v != t else "")))
        res.sort()
        return [s for _, s in res]

    def press(self, name):
        r = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        assert "handled:" in r, (name, r)

    def try_press(self, name):
        r = self.rc("ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
        return "handled:" in r

    def click(self, x, y, shift=0):
        for k in ["move", "click"]:
            self.rc("mouse", "k=" + k, f"x={round(x)}", f"y={round(y)}", f"shift={shift}", "wait=1")

    def set_field_by_label(self, label_text, new_val):
        ns = self.nodes()
        # Find static_text with label_text on right panel, then text_field on same row (similar y)
        ly = None
        for n in ns:
            b = n.get("bounds") or [0, 0, 0, 0]
            if n.get("role") == "static_text" and (n.get("text") == label_text or n.get("name") == label_text) and b[0] >= 1070 and b[2] > 0:
                ly = b[1]
                break
        assert ly is not None, f"label {label_text} not found"
        tf = None
        for n in ns:
            b = n.get("bounds") or [0, 0, 0, 0]
            if n.get("role") == "text_field" and b[0] >= 1070 and b[2] > 0 and abs(b[1] - ly) < 15:
                tf = n
                break
        assert tf is not None, f"text_field for {label_text} not found"
        b = tf["bounds"]
        self.click(b[0] + b[2] // 2, b[1] + b[3] // 2)
        self.rc("key", "c=KeyA", "logo=1", "wait=1")
        self.rc("key", "c=Backspace", "wait=1")
        self.rc("text", f"t={new_val}", "wait=1")
        # Read back full value via json=1 before Return (N-364)
        for n in self.nodes():
            if n["id"] == tf["id"]:
                got = n.get("value") or n.get("text") or ""
                assert got == new_val, f"field readback mismatch: got {got!r} want {new_val!r}"
        self.rc("key", "c=ReturnKey", "wait=1")

    def wait_settled(self, row_name=None):
        if row_name:
            self.wait(lambda: any(n.get("role") == "button" and n.get("name") == row_name for n in self.nodes()), row_name)
            self.press(row_name)
        def ok():
            ns = self.nodes()
            all_t = " ".join((n.get("text") or "") + " " + (n.get("name") or "") for n in ns)
            if "checking exact geometry" in all_t or "Building" in all_t or "Finding" in all_t:
                return False
            return True
        self.wait(ok, "settled")
        time.sleep(0.3)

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

# ---- PHASE 1B: CASE 4a (Plane over rounded strip -> Sketch Point -> Hole) and 4b (Plane -> Sketch Circle -> Extrude Cut) on main ----
print("=== CASE 4a: Plane over rounded strip + Sketch Point + Hole on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c4a_main", CASE0)
try:
    w.wait_settled("Shell 1")
    w.press("Plane")
    time.sleep(0.2)
    print("After Plane press, status:", w.status_text(), flush=True)
    # List visible plane choice buttons
    pbtns = [n["name"] for n in w.nodes() if n.get("role") == "button" and (n.get("bounds") or [0,0,0,0])[2] > 0 and "plane" in (n.get("name") or "").lower()]
    print("Plane choice buttons:", pbtns, flush=True)
    # Press Right Plane (x = 0, normal +X)
    right_btn = next((b for b in pbtns if "right" in b.lower()), "Right Plane")
    w.press(right_btn)
    w.wait_settled("Plane 1")
    print("Plane 1 status:", w.status_text(), flush=True)
    print("Plane 1 props:", w.props_lines(), flush=True)
    # Move Plane 1 to x = 17 (just inside the cavity opposite the rounded strip at x ~ 18.17..20, y ~ 20..22!)
    w.set_field_by_label("Distance", "17")
    w.wait_settled("Plane 1")
    print("After Offset 17:", w.status_text(), w.props_lines(), flush=True)
    # Sketch on Face (with Plane 1 selected)
    w.press("Sketch on Face")
    time.sleep(0.3)
    print("Sketch 2 on Plane 1 status:", w.status_text(), flush=True)
    # Check sketch toolbar buttons
    sbtns = [n["name"] for n in w.nodes() if n.get("role") == "button" and (n.get("bounds") or [0,0,0,0])[2] > 0 and (n.get("bounds") or [0,0,0,0])[1] < 130]
    print("Sketch buttons:", sbtns, flush=True)
    # Put a Point right opposite the rounded strip!
    # In Sketch on Right Plane (x=17): canvas shows Y vs Z. Let's grab a screenshot and also click right on the corner strip!
    w.press("Fit")
    w.rc("grab", "out=" + str(BASE / "c4a_main/sketch_on_plane.png"))
    w.press("Point")
    # Center of part in Right view is (y=20, z=5) -> right near the canvas center! Let's compute exact canvas center:
    cv = next(n["bounds"] for n in w.nodes() if n.get("role") == "canvas")
    # In Right view (looking along +X or -X), center of 40x40x10 is (y=20, z=5).
    # The rounded strip spans y in [20, 22], z in [2, 10]! So (y=21, z=6) is right above/beside center (y=20, z=5)!
    # Let's click right near canvas center (cv[0]+cv[2]//2, cv[1]+cv[3]//2)!
    w.click(cv[0] + cv[2] // 2 + 8, cv[1] + cv[3] // 2 - 5)
    print("After Point click:", w.status_text(), flush=True)
    w.press("Finish Sketch")
    time.sleep(0.3)
    print("After Finish Sketch:", w.status_text(), flush=True)
    # Now with Sketch 2 selected, press Hole!
    w.press("Sketch 2")
    w.press("Hole")
    time.sleep(0.5)
    print("After Hole on Sketch 2:", w.status_text(), flush=True)
    if any(n.get("name") == "Hole 2" for n in w.nodes()):
        w.wait_settled("Hole 2")
        print("Hole 2 props on main:", w.props_lines(), flush=True)
        w.press("Save")
        w.wait(lambda: "Hole 2" in w.part.read_text(), "save case4a")
        shutil.copyfile(w.part, BASE / "case4a_plane_hole_main.solid.unchecked")
        w.zoom_corner_iso()
        w.rc("grab", "out=" + str(BASE / "c4a_main/result_main.png"))
    else:
        print("Hole 2 NOT created; status:", w.status_text(), flush=True)
finally:
    print("c4a_main quit:", w.close(), flush=True)

print("\n=== CASE 4b: Plane over rounded strip + Sketch Circle + Extrude Cut on main ===", flush=True)
w = Win(MAIN_ROOT, BASE / "c4b_main", CASE0)
try:
    w.wait_settled("Shell 1")
    w.press("Plane")
    time.sleep(0.2)
    pbtns = [n["name"] for n in w.nodes() if n.get("role") == "button" and (n.get("bounds") or [0,0,0,0])[2] > 0 and "plane" in (n.get("name") or "").lower()]
    right_btn = next((b for b in pbtns if "right" in b.lower()), "Right Plane")
    w.press(right_btn)
    w.wait_settled("Plane 1")
    w.set_field_by_label("Distance", "17")
    w.wait_settled("Plane 1")
    w.press("Sketch on Face")
    w.press("Fit")
    w.press("Circle")
    cv = next(n["bounds"] for n in w.nodes() if n.get("role") == "canvas")
    cx, cy = cv[0] + cv[2] // 2 + 8, cv[1] + cv[3] // 2 - 5
    w.click(cx, cy)
    w.click(cx + 12, cy)
    w.press("Finish Sketch")
    w.press("Sketch 2")
    w.press("Extrude Cut")
    time.sleep(0.5)
    print("After Extrude Cut:", w.status_text(), flush=True)
    # Find the new Cut row
    cut_rows = [n["name"] for n in w.nodes() if n.get("role") == "button" and ("Cut" in (n.get("name") or "") or "Extrude 2" in (n.get("name") or "")) and (n.get("bounds") or [0,0,0,0])[0] < 230]
    print("Cut rows:", cut_rows, flush=True)
    if cut_rows:
        w.wait_settled(cut_rows[-1])
        print("Cut props on main:", w.props_lines(), flush=True)
        w.press("Save")
        time.sleep(0.3)
        shutil.copyfile(w.part, BASE / "case4b_plane_cut_main.solid.unchecked")
        w.zoom_corner_iso()
        w.rc("grab", "out=" + str(BASE / "c4b_main/result_main.png"))
finally:
    print("c4b_main quit:", w.close(), flush=True)
