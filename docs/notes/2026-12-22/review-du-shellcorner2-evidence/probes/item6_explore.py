#!/usr/bin/env python3
"""Item 6 Part A: In a hidden window of main (reviewRm), make the L + far Hole + 2 mm Shell by clicking,
then probe clicking the cavity floor, edge beside corner, rounded strip face, rounded strip edges,
and Plane + Sketch Point + Hole / Plane + Sketch Circle + Cut."""
import os, re, shutil, subprocess, sys, time, math
from pathlib import Path

MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
BASE_OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/item6")
STOCK = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/notes/shellcorner1-stage2-evidence/saved/L-far-hole.solid.unchecked")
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

    def status_line(self):
        t = self.ui()
        for line in t.splitlines():
            if 'name="status"' in line or 'status' in line.lower():
                pass
        # Grab full json of status or find status text
        lines = [l.strip() for l in t.splitlines() if "text " in l or "label " in l]
        return lines[-3:] if lines else []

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

    def screen_front(self, x_w, y_w, size=(40., 40., 10.), centre=(20., 20., 5.)):
        self.press("Front")
        self.press("Fit")
        x, y, w, h = self.rect(None, "canvas")
        half = min(math.atan(math.tan(math.radians(16)) * w / h), math.radians(16))
        scale = h * math.sin(half) / (1.08 * math.tan(math.radians(16)) * math.hypot(*size))
        return x + w / 2 + (x_w - centre[0]) * scale, y + h / 2 - (y_w - centre[1]) * scale

    def wait_settled(self, row_name):
        self.wait(lambda: f'button "{row_name}"' in self.ui(), row_name)
        self.press(row_name)
        def ok():
            t = self.ui()
            if "checking exact geometry" in t or "Building" in t:
                return False
            m = re.search(r"\bvolume ([\d.,]+) mm3", t)
            if m and "approximate:" not in t and "about " not in t:
                return m[0]
        return self.wait(ok, row_name + " settled")

    def close(self):
        if self.p.poll() is None:
            self.rc("quit")
            self.p.wait(timeout=HANG)
        self.log.close()
        return self.p.returncode

w = Win(MAIN_ROOT, BASE_OUT / "step0_main", STOCK)
try:
    w.press("Select")
    px, py = w.screen_front(5.0, 35.0)
    w.click(px, py)
    w.press("Shell")
    vol = w.wait_settled("Shell 1")
    print("Shell 1 on main:", vol, flush=True)
    w.press("Save")
    w.wait(lambda: "Shell" in w.part.read_text(), "save shell")
    shutil.copyfile(w.part, BASE_OUT / "case0_shell_main.solid.unchecked")

    # Dump remote help so we know all commands
    print("REMOTE HELP:\n" + w.rc("help"), flush=True)

    # Probe what clicking near the rounded strip selects in Front view (zoomed in!)
    # Corner is at (20, 20), rounded strip arc goes from (18, 20) to (20, 22), center (20, 20), r=2
    # Midpoint of arc is at (20 - sqrt(2), 20 + sqrt(2)) = (18.5858, 21.4142)
    # Wait: in Front view (+Z looking down), the rounded strip is vertical (cylinder axis Z), so it projects to an arc (1D)!
    # Let's tilt slightly from Front view (drag middle/right mouse or press Isometric) so the rounded strip face is visible!
    w.press("Iso")
    w.press("Fit")
    w.rc("grab", "out=" + str(BASE_OUT / "step0_main/iso.png"))
    # Print the UI buttons so we know exact button names (Plane, Sketch on Face, Fillet, Chamfer, Hole, Extrude Cut, etc.)
    ui_txt = w.ui()
    (BASE_OUT / "step0_main/ui.txt").write_text(ui_txt)
    btns = re.findall(r'button "([^"]+)"', ui_txt)
    print("BUTTONS:", btns, flush=True)
finally:
    rc_code = w.close()
    print("step0_main quit exit:", rc_code, flush=True)
