#!/usr/bin/env python3
"""Item 6 Phase 2: Open every main-saved file in trial's hidden window (reviewP),
report tree / status / Properties for every row, test repairing the strip-edge Fillet
by picking again, press Save, and diff before vs after repair."""
import difflib, json, os, re, shutil, subprocess, sys, time
from pathlib import Path

TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
BASE = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-du/item6")
HANG = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().split()[0])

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

    def tree_items(self):
        rows = []
        for n in self.nodes():
            b = n.get("bounds") or [0, 0, 0, 0]
            if b[2] > 0 and b[0] < 230 and 170 <= b[1] <= 740 and n.get("role") in ("button", "static_text"):
                rows.append((b[1], b[0], n["role"], n.get("text") or n.get("name") or ""))
        rows.sort()
        return rows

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

    def click(self, x, y):
        for k in ["move", "click"]:
            self.rc("mouse", "k=" + k, f"x={round(x)}", f"y={round(y)}", "shift=0", "wait=1")

    def wait_settled(self):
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

files = [
    ("case3a_strip_fillet", BASE / "case3_strip_front_arc_fillet_main.solid.unchecked"),
    ("case3b_strip_chamfer", BASE / "case3_strip_front_arc_chamfer_main.solid.unchecked"),
    ("case4a_plane_hole", BASE / "case4a_plane_hole_main.solid.unchecked"),
    ("case4b_plane_cut", BASE / "case4b_plane_cut_main.solid.unchecked"),
]

for tag, path in files:
    print(f"\n==================== {tag} on TRIAL ====================", flush=True)
    w = Win(TRIAL_ROOT, BASE / f"open_{tag}_trial", path)
    try:
        w.wait_settled()
        print("Initial status:", w.status_text(), flush=True)
        tree = w.tree_items()
        print("Tree:", [(r, t) for _, _, r, t in tree], flush=True)
        # Click every button row in the tree and read its status + Properties!
        seen = set()
        for _, _, role, label in tree:
            if role == "button" and label and label not in seen:
                seen.add(label)
                w.press(label)
                w.wait_settled()
                st = w.status_text()
                pr = [l for l in w.props_lines() if any(k in l for k in ("volume", "Mass", "area", "failed", "edge", "face", "Pick", "Use Pick", "Replace", "Repair", "At the", "Depth", "Radius", "Size", "Thickness", "no longer", "lost", "missing", "error", "Error", "approximate", "about "))]
                print(f"  Row [{label}] status={st!r}", flush=True)
                for p_line in pr:
                    print(f"    {p_line}", flush=True)

        if tag in ("case4a_plane_hole", "case4b_plane_cut"):
            w.zoom_corner_iso()
            w.rc("grab", "out=" + str(BASE / f"open_{tag}_trial/result_trial.png"))

        # Repair test on case3a_strip_fillet: pick a surviving edge beside the corner and press Use Pick, then Save and diff!
        if tag == "case3a_strip_fillet":
            before_text = w.part.read_text()
            w.zoom_corner_iso()
            w.press("Fillet 1 (failed)")
            w.wait_settled()
            w.press("Use Pick")
            time.sleep(0.2)
            print("  [REPAIR] After Use Pick, status:", w.status_text(), flush=True)
            w.click(553, 550)
            time.sleep(0.2)
            print("  [REPAIR] After clicking (553,550), status:", w.status_text(), flush=True)
            w.press("Use Pick")
            w.wait_settled()
            print("  [REPAIR] After 2nd Use Pick, status:", w.status_text(), flush=True)
            print("  [REPAIR] Tree after repair:", [(r, t) for _, _, r, t in w.tree_items()], flush=True)
            w.press("Fillet 1")
            w.wait_settled()
            print("  [REPAIR] Repaired Fillet 1 props:", [l for l in w.props_lines() if any(k in l for k in ("volume", "Mass", "area", "edge", "Radius"))], flush=True)
            w.press("Save")
            time.sleep(0.4)
            after_text = w.part.read_text()
            shutil.copyfile(w.part, BASE / "case3a_strip_fillet_repaired_trial.solid.unchecked")
            diff = "".join(difflib.unified_diff(before_text.splitlines(True), after_text.splitlines(True), "before", "after"))
            print("  [REPAIR] Diff before vs after Save:\n" + diff, flush=True)
    finally:
        print(f"{tag} trial quit:", w.close(), flush=True)
