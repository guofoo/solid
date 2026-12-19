"""Step 4 hidden private window replay of review BZ item 5 (N-472):
Boss with Fillet -> Linear Pattern of boss -> verify Fillet 1 stands & volume 102991.416 ->
Undo (100991.416) -> Redo (102991.416) -> Save -> quit -> reopen -> verify 102991.416 -> quit.
"""
import contextlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HANG = 180
ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/agyE")
OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/window_item5")
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"

DATA_DIR = OUT / "data"
LOCK_DIR = OUT / "locks"
DATA_DIR.mkdir(parents=True, exist_ok=True)
LOCK_DIR.mkdir(parents=True, exist_ok=True)

ENV = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS="1",
    MAKEPAD_WINDOW="1320x900@1",
    SOLID_DATA_DIR=str(DATA_DIR),
    SOLID_LOCK_DIR=str(LOCK_DIR),
)

LOG = []


def note(label, value):
    line = f"{label}: {value}"
    print(line, flush=True)
    LOG.append(line)


def wait_for(read, accept, description):
    deadline = time.monotonic() + HANG
    last = None
    while True:
        last = read()
        if accept(last):
            return last
        if time.monotonic() >= deadline:
            raise AssertionError(f"timed out waiting for {description}; last={last}")
        time.sleep(0.08)


class Window:
    def __init__(self, path, log_path):
        self.path = path
        self.log_path = log_path
        self.process = None

    def remote(self, *args):
        return subprocess.run(
            [str(REMOTE), str(self.process.pid), *args],
            text=True,
            capture_output=True,
            timeout=HANG,
        )

    def rc(self, *args):
        res = self.remote(*args)
        res.check_returncode()
        assert "Refused" not in res.stdout, (args, res.stdout)
        return res.stdout

    def ui(self):
        return self.rc("ui")

    def ui_json(self, *args):
        return json.loads(self.rc("ui", *args, "json=1"))

    def expect(self, text):
        return wait_for(self.ui, lambda t: text in t, f"ui containing {text!r}")

    def settled_volume(self, target_vol):
        def ok(tree):
            if "checking exact geometry" in tree or "building" in tree.lower():
                return False
            m = re.search(r"mm, volume ([0-9.]+) mm3", tree)
            return m is not None and abs(float(m.group(1)) - target_vol) < 0.002

        tree = wait_for(self.ui, ok, f"exact volume {target_vol}")
        return tree

    def press(self, name, role="button", action="press"):
        self.expect(f'{role} "{name}"')
        out = self.rc("ui", "act", f'q=role={role} name="{name}"', action, "wait=1")
        assert "handled:" in out, (name, out)

    def select_row(self, name):
        self.press(name)
        wait_for(
            self.ui,
            lambda t: f'text_field ="{name}"' in t,
            f"selected row {name}",
        )

    def front_click(self, pt3, bb_min=(-50.0, -50.0, 0.0), bb_max=(50.0, 50.0, 20.0)):
        node = self.rc("ui", "find", "role=canvas")
        x, y, w, h = map(int, re.search(r"(\d+),(\d+) (\d+)x(\d+)", node).groups())
        cx = 0.5 * (bb_min[0] + bb_max[0])
        cy = 0.5 * (bb_min[1] + bb_max[1])
        dx = bb_max[0] - bb_min[0]
        dy = bb_max[1] - bb_min[1]
        dz = bb_max[2] - bb_min[2]
        radius = 0.5 * math.sqrt(dx * dx + dy * dy + dz * dz)
        half_v = math.radians(16.0)
        aspect = w / h
        half_h = math.atan(math.tan(half_v) * aspect)
        dist = radius / math.sin(min(half_v, half_h)) * 1.08
        half_height_mm = dist * math.tan(half_v)
        px_per_mm = (h * 0.5) / half_height_mm
        sx = round(x + w * 0.5 + (pt3[0] - cx) * px_per_mm)
        sy = round(y + h * 0.5 - (pt3[1] - cy) * px_per_mm)
        self.rc("mouse", "k=move", f"x={sx}", f"y={sy}", "wait=1")
        self.rc("click", f"x={sx}", f"y={sy}", "wait=1")
        return sx, sy

    def snapshot(self, tag):
        tree = self.ui()
        note(f"=== {tag} ===", "")
        for line in tree.splitlines():
            if any(
                k in line
                for k in (
                    'button "Part ',
                    'button "Extrude ',
                    'button "Sketch ',
                    'button "Union ',
                    'button "Fillet ',
                    'button "Linear Pattern',
                    "volume ",
                    "Mass ",
                    "edge picked",
                    "Fillet 1:",
                    "Created ",
                    "Selected ",
                    "Saved ",
                    "Undid",
                    "Redid",
                    "Linear Pattern 1:",
                    "status",
                )
            ):
                note("  ui", line.strip())
        # Also inspect status / volume / properties via json=1 (N-364)
        j = self.ui_json()
        def walk(n):
            val = n.get("value") or n.get("name") or ""
            if isinstance(val, str) and (
                "volume" in val
                or "Fillet 1" in val
                or "Linear Pattern 1" in val
                or "Saved " in val
                or "Undid" in val
                or "Redid" in val
            ):
                note("  json", f"{n.get('role')}={val!r}")
            for ch in n.get("children", []):
                walk(ch)
        if isinstance(j, dict):
            walk(j)
        elif isinstance(j, list):
            for el in j:
                if isinstance(el, dict):
                    walk(el)
        return tree

    def grab(self, name):
        p = OUT / f"{name}.png"
        self.rc("grab", f"out={p}")
        assert p.stat().st_size > 1000, p


@contextlib.contextmanager
def launch(path, log_name):
    w = Window(path, OUT / f"{log_name}.log")
    with w.log_path.open("w") as sink:
        w.process = subprocess.Popen(
            [str(APP), "--remote", str(path)],
            env=ENV,
            stdout=sink,
            stderr=sink,
        )
        note("launch", f"{log_name} pid={w.process.pid} file={path}")
        try:
            def ready():
                if w.process.poll() is not None:
                    raise AssertionError(f"{log_name} exited early: {w.process.poll()}")
                return w.remote("ui")

            wait_for(
                ready,
                lambda r: r.returncode == 0 and "3D view" in r.stdout,
                f"{log_name} remote ready",
            )
            yield w
        finally:
            if w.process.poll() is None:
                res = w.rc("quit")
                note("quit", f"{log_name} pid={w.process.pid} -> {res.strip()}")
                w.process.wait(timeout=HANG)
            assert w.process.poll() == 0, f"{log_name} exit code {w.process.poll()}"
            note("exited", f"{log_name} pid={w.process.pid} exit=0")


def main():
    work_file = OUT / "item5-run.solid"
    shutil.copy(OUT / "boss-feature.solid", work_file)

    with launch(work_file, "session1") as w:
        w.press("Part 1")
        w.settled_volume(101000.0)
        w.snapshot("01 opened boss-feature")

        w.press("Front")
        w.press("Fit")
        sx, sy = w.front_click((-15.0, -15.0, 20.0))
        note("clicked edge (-15,-15,20)", f"screen=({sx},{sy})")
        w.expect("Extrude 2 edge (Line 2 / end)")
        w.snapshot("02 edge picked")

        w.press("Fillet")
        w.expect('button "Fillet 1"')
        w.settled_volume(100991.416)
        w.snapshot("03 after Fillet 1")
        w.grab("03-fillet")

        w.select_row("Union 1")
        w.press("Linear Pattern")
        w.expect('button "Linear Pattern 1"')
        tree = w.settled_volume(103000.0)
        assert 'button "Fillet 1"' in tree, "Fillet 1 missing from tree"
        assert 'button "Fillet 1 (failed)"' not in tree, "Fillet 1 failed after Linear Pattern!"
        w.snapshot("04 after Linear Pattern (Fillet 1 stands)")
        w.grab("04-after-pattern")

        w.select_row("Fillet 1")
        tree = w.settled_volume(102991.416)
        assert "is gone" not in tree, "Fillet 1 shows is gone!"
        assert 'button "Fillet 1 (failed)"' not in tree, "Fillet 1 failed when selected!"
        w.snapshot("05 Fillet 1 selected (102991.416)")
        w.grab("05-fillet-selected")

        w.press("Undo")
        w.select_row("Fillet 1")
        tree = w.settled_volume(100991.416)
        assert 'button "Linear Pattern 1"' not in tree, "Linear Pattern 1 still in tree after Undo!"
        assert 'button "Fillet 1"' in tree, "Fillet 1 missing after Undo!"
        w.snapshot("06 after Undo (100991.416)")

        w.press("Redo")
        w.expect('button "Linear Pattern 1"')
        w.select_row("Fillet 1")
        tree = w.settled_volume(102991.416)
        assert 'button "Fillet 1"' in tree, "Fillet 1 missing after Redo!"
        assert 'button "Fillet 1 (failed)"' not in tree, "Fillet 1 failed after Redo!"
        w.snapshot("07 after Redo (102991.416)")

        w.press("Save")
        w.expect("Saved " + str(work_file))
        w.snapshot("08 after Save")

    # Reopen saved file in a fresh hidden window
    with launch(work_file, "session2-reopen") as w2:
        w2.expect('button "Linear Pattern 1"')
        w2.expect('button "Fillet 1"')
        w2.select_row("Fillet 1")
        tree = w2.settled_volume(102991.416)
        assert 'button "Fillet 1 (failed)"' not in tree, "Fillet 1 failed on reopen!"
        assert "is gone" not in tree, "Fillet 1 shows is gone on reopen!"
        w2.snapshot("09 reopened Fillet 1 selected (102991.416)")
        w2.grab("09-reopened")

    (OUT / "replay_transcript.txt").write_text("\n".join(LOG) + "\n")
    note("RESULT", "ALL HIDDEN WINDOW CHECKS PASSED")


if __name__ == "__main__":
    main()
