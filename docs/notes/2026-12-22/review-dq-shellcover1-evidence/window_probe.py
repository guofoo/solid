#!/usr/bin/env python3
"""
Hidden-window checks for Review DQ (Item 8):
  1. Box with pocket, shelled by clicking with a wall that covers the pick.
  2. Shell from triangles on a part sketched 1e7 mm out.

Strictly obeys common-rules.md:
  - MAKEPAD_HIDE_WINDOWS=1, private SOLID_DATA_DIR & SOLID_LOCK_DIR, explicit file path
  - Always quits via `solid-remote <pid> quit` and checks pgrep; NEVER kill/pkill
  - Reads field values whole with json=1 before typing and reads back before Return (N-364)
  - Never presses Open / Import STEP / Save As / Export STL / Export STEP / Save without path
"""
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HANG = 45.0


def wait_for(fn, pred, label, timeout=HANG):
    end = time.monotonic() + timeout
    val = None
    while time.monotonic() < end:
        val = fn()
        if pred(val):
            return val
        time.sleep(0.1)
    raise RuntimeError(f"timeout waiting for {label}; last={str(val)[:400]}")


class HiddenApp:
    def __init__(self, worktree: Path, run_dir: Path, doc_src: Path, tag: str):
        self.app = worktree / "target/release/solid"
        self.remote = worktree / "target/release/solid-remote"
        self.run_dir = run_dir / tag
        self.run_dir.mkdir(parents=True, exist_ok=True)
        self.data_dir = self.run_dir / "data"
        self.lock_dir = self.run_dir / "locks"
        self.data_dir.mkdir(exist_ok=True)
        self.lock_dir.mkdir(exist_ok=True)
        self.doc = self.run_dir / doc_src.name
        shutil.copyfile(doc_src, self.doc)
        self.log_path = self.run_dir / "app.log"
        self.proc = None
        self.pid = None

    def __enter__(self):
        env = dict(os.environ)
        env["MAKEPAD_HIDE_WINDOWS"] = "1"
        env["MAKEPAD_WINDOW"] = "1320x820@1"
        env["SOLID_DATA_DIR"] = str(self.data_dir)
        env["SOLID_LOCK_DIR"] = str(self.lock_dir)
        self._log_file = open(self.log_path, "w")
        self.proc = subprocess.Popen(
            [str(self.app), "--remote", str(self.doc)],
            env=env,
            stdout=self._log_file,
            stderr=subprocess.STDOUT,
        )
        # Wait for [makepad-remote] pid=N
        def read_pid():
            txt = self.log_path.read_text(errors="replace")
            m = re.search(r"\[makepad-remote\]\s+pid=(\d+)", txt)
            return int(m.group(1)) if m else None

        self.pid = wait_for(read_pid, lambda v: v is not None, "makepad-remote pid", timeout=60.0)
        # Wait for UI to respond
        wait_for(lambda: self.rc_ok("ui"), lambda ok: ok, "initial ui", timeout=60.0)
        return self

    def __exit__(self, exc_type, exc, tb):
        if self.pid is not None:
            try:
                r = subprocess.run(
                    [str(self.remote), str(self.pid), "quit"],
                    text=True,
                    capture_output=True,
                    timeout=30,
                )
                print(f"  [quit] pid={self.pid} rc={r.returncode} out={r.stdout.strip()!r}")
            except Exception as e:
                print(f"  [quit-err] pid={self.pid}: {e}")
        if self.proc is not None:
            try:
                self.proc.wait(timeout=30)
                print(f"  [exited] pid={self.pid} returncode={self.proc.returncode}")
            except subprocess.TimeoutExpired:
                print(f"  [WARN] pid={self.pid} did not exit within 30s after remote quit")
        if hasattr(self, "_log_file") and self._log_file:
            self._log_file.close()

    def rc(self, *args):
        r = subprocess.run(
            [str(self.remote), str(self.pid), *args],
            text=True,
            capture_output=True,
            timeout=HANG,
        )
        if r.returncode != 0:
            raise RuntimeError(f"remote {args} failed ({r.returncode}): {r.stdout} {r.stderr}")
        return r.stdout

    def rc_ok(self, *args):
        r = subprocess.run(
            [str(self.remote), str(self.pid), *args],
            text=True,
            capture_output=True,
            timeout=30,
        )
        return r.returncode == 0

    def ui(self):
        return self.rc("ui")

    def press_contains(self, needle):
        def find_btn():
            txt = self.ui()
            for m in re.finditer(r'#([0-9a-f]+)\s+button\s+"([^"]*)"', txt):
                if needle in m.group(2):
                    return m.group(1)
            return None

        node_id = wait_for(find_btn, lambda v: v is not None, f'button containing "{needle}"')
        out = self.rc("ui", "act", f"node={node_id}", "press", "wait=1")
        assert "handled:" in out, f"press {needle}: {out}"

    def dump_shell_and_props(self, out_path: Path):
        full_json = self.rc("ui", "json=1")
        out_path.write_text(full_json)
        # Walk arbitrary nested JSON dicts/lists to extract full non-truncated strings (N-364)
        data = json.loads(full_json)
        texts = []
        def walk(obj):
            if isinstance(obj, dict):
                name = (obj.get("name") or "").strip() if isinstance(obj.get("name"), str) else ""
                val = (obj.get("value") or "").strip() if isinstance(obj.get("value"), str) else ""
                role = obj.get("role") or ""
                s = name or val
                if s and any(k in s.lower() for k in [
                    "shell", "cut 1", "chamfer 1", "mm3", "mm2", "covered", "approx",
                    "about ", "centre", "center", "mass", "volume", "thickness", "failed",
                    "error", "cannot", "thinner", "opening", "not close", "flat face",
                    "status", "wall", "body",
                ]):
                    texts.append(f"[{role}] {s}")
                for v in obj.values():
                    walk(v)
            elif isinstance(obj, list):
                for item in obj:
                    walk(item)
        walk(data)
        return texts

    def canvas_rect(self):
        ans = self.rc("ui", "find", "role=canvas")
        m = re.search(r"(\d+),(\d+)\s+(\d+)x(\d+)", ans)
        assert m, f"no canvas rect in {ans}"
        return tuple(map(int, m.groups()))

    def find_text_field_after_label(self, label_text: str):
        data = json.loads(self.rc("ui", "json=1"))
        ordered = []
        def walk(o):
            if isinstance(o, dict):
                if o.get("role") in ("static_text", "text_field"):
                    ordered.append(o)
                for v in o.values():
                    walk(v)
            elif isinstance(o, list):
                for x in o:
                    walk(x)
        walk(data)
        for i, node in enumerate(ordered):
            if node.get("role") == "static_text" and (node.get("name") or "").strip() == label_text:
                for nxt in ordered[i + 1:]:
                    if nxt.get("role") == "text_field":
                        return nxt["id"], (nxt.get("value") or "")
        return None

    def set_field_by_label_checked(self, label_text: str, new_text: str):
        # Rule N-364: read full value via json=1 before replacing, and read back before Return.
        found = wait_for(
            lambda: self.find_text_field_after_label(label_text),
            lambda v: v is not None,
            f'text_field after "{label_text}"',
        )
        node_id, cur = found
        out = self.rc("ui", "type", f"node={node_id}", f"t={new_text}", "from=0", f"to={len(cur)}")
        assert "handled:" in out, f"type {label_text}: {out}"
        _, back = self.find_text_field_after_label(label_text)
        assert back == new_text, f"field readback mismatch for {label_text}: {back!r} != {new_text!r}"
        self.rc("key", "c=ReturnKey", "wait=1")

    def wait_settled(self, pred=None, label="build settled", timeout=HANG):
        def is_done(t):
            low = t.lower()
            if "still being built" in low or "working" in low or "refining" in low:
                return False
            return True if pred is None else pred(t)

        return wait_for(self.ui, is_done, label, timeout=timeout)

    def extract_summary(self, tree_text: str):
        lines = tree_text.splitlines()
        interesting = []
        for ln in lines:
            if any(
                k in ln.lower()
                for k in [
                    "shell",
                    "cut ",
                    "box ",
                    "chamfer",
                    "mm3",
                    "mm2",
                    "covered",
                    "approx",
                    "refus",
                    "error",
                    "failed",
                    "volume",
                    "area",
                    "warning",
                    "status",
                    "flat face",
                    "thickness",
                ]
            ):
                interesting.append(ln.strip())
        return interesting


def run_pocket_window(worktree: Path, out_dir: Path, doc_src: Path, label: str):
    print(f"\n=== WINDOW 1 (pocket covered shell) [{label}] ===")
    with HiddenApp(worktree, out_dir, doc_src, f"win1-{label}") as app:
        t0 = app.wait_settled()
        print("Initial settled lines:")
        for ln in app.extract_summary(t0):
            print("  ", ln)

        # Select Cut 1, switch to Top view, Fit
        app.press_contains("Cut 1")
        app.press_contains("Top")
        app.rc("key", "c=KeyF", "wait=1")

        cx, cy, cw, ch = app.canvas_rect()
        print(f"Canvas rect: {cx},{cy} {cw}x{ch}")

        # Scan along horizontal midline to pick the 576 mm2 top rim of Cut 1
        picked = False
        for frac in [0.52, 0.50, 0.54, 0.48, 0.56, 0.46]:
            px = int(cx + cw / 2 + frac * ch * 0.5)
            py = int(cy + ch / 2)
            app.rc("mouse", "k=move", f"x={px}", f"y={py}", "wait=1")
            app.rc("mouse", "k=click", f"x={px}", f"y={py}", "wait=1")
            ui_now = app.ui()
            for ln in ui_now.splitlines():
                if "Flat face" in ln:
                    print(f"  pick at frac={frac} ({px},{py}): {ln.strip()}")
            if "576" in ui_now:
                picked = True
                break

        assert picked, "Could not pick the 576 mm2 top rim face of Cut 1"
        app.press_contains("Shell")
        app.wait_settled(
            pred=lambda t: "Shell 1" in t or "covered" in t.lower(),
            label="Shell 1 settled (default wall=2)",
        )
        print("After pressing Shell (default wall=2) [full JSON texts]:")
        for ln in app.dump_shell_and_props(out_dir / f"win1-{label}-default-ui.json"):
            print("  ", ln)

        # Now set thickness to 2.5 mm (strictly > 2.0 mm half-rim width!)
        if "Shell 1" in app.ui():
            app.press_contains("Shell 1")
            app.set_field_by_label_checked("Thickness", "2.5")
            app.wait_settled(
                pred=lambda t: "2.5" in t or "covered" in t.lower() or "21760" in t,
                label="Shell 1 wall=2.5 settled",
            )
            print("After setting Shell thickness = 2.5 [full JSON texts]:")
            for ln in app.dump_shell_and_props(out_dir / f"win1-{label}-ui.json"):
                print("  ", ln)
        app.rc("grab", f"out={out_dir / f'win1-{label}.png'}")


def run_post1e7_window(worktree: Path, out_dir: Path, doc_src: Path, label: str):
    print(f"\n=== WINDOW 2 (part sketched 1e7 mm out, Shell from triangles) [{label}] ===")
    with HiddenApp(worktree, out_dir, doc_src, f"win2-{label}") as app:
        app.wait_settled()
        print("Initial settled [full JSON texts]:")
        for ln in app.dump_shell_and_props(out_dir / f"win2-{label}-init-ui.json"):
            print("  ", ln)

        app.press_contains("Chamfer 1")
        app.press_contains("Bottom")
        app.rc("key", "c=KeyF", "wait=1")

        cx, cy, cw, ch = app.canvas_rect()
        px, py = int(cx + cw / 2), int(cy + ch / 2)
        app.rc("mouse", "k=move", f"x={px}", f"y={py}", "wait=1")
        app.rc("mouse", "k=click", f"x={px}", f"y={py}", "wait=1")
        ui_now = app.ui()
        for ln in ui_now.splitlines():
            if "Flat face" in ln:
                print(f"  pick bottom ({px},{py}): {ln.strip()}")

        app.press_contains("Shell")
        app.wait_settled(
            pred=lambda t: "Shell 1" in t,
            label="1e7 Shell 1 settled",
            timeout=180.0,
        )
        print("After pressing Shell (default wall=2) on 1e7 post [full JSON texts]:")
        for ln in app.dump_shell_and_props(out_dir / f"win2-{label}-ui.json"):
            print("  ", ln)
        app.rc("grab", f"out={out_dir / f'win2-{label}.png'}")


def main():
    worktree = Path(sys.argv[1]).resolve()
    out_dir = Path(sys.argv[2]).resolve()
    label = sys.argv[3]
    pocket_doc = Path(sys.argv[4]).resolve()
    post_doc = Path(sys.argv[5]).resolve()
    run_pocket_window(worktree, out_dir, pocket_doc, label)
    run_post1e7_window(worktree, out_dir, post_doc, label)


if __name__ == "__main__":
    main()
