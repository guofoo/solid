#!/usr/bin/env python3
"""Independent hidden-window harness for review CL (trial vs main)."""
import contextlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
import time

TRIAL_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewL")
MAIN_ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewLm")
REPORT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cl")
HANG_SECONDS = int((TRIAL_ROOT / "tools/gate/hang-seconds").read_text().strip())

FORBIDDEN_BUTTONS = {"Open", "Import STEP", "Save As", "Export STL", "Export STEP"}
BUSY_RE = re.compile(
    r"checking exact geometry|\(checking\)|updating\.\.\.|building exact|"
    r"Building Chamfer|Building Hole|Building Fillet|Building Mirror|Building Pattern|"
    r"Building Shell|Building Extrude|Checking the input",
    re.I,
)


class AppWindow:
    def __init__(self, which: str, label: str, doc_path: Path, home: Path):
        self.which = which
        self.label = label
        self.root = TRIAL_ROOT if which == "trial" else MAIN_ROOT
        self.bin_dir = self.root / "target/release"
        self.doc_path = doc_path
        self.home = home
        self.trace_path = home / "app.log"
        self.proc = None
        self.nodes = []

    def rc(self, *args, check=True):
        cmd = [str(self.bin_dir / "solid-remote"), str(self.proc.pid), *args]
        r = sp.run(cmd, capture_output=True, text=True, timeout=HANG_SECONDS)
        if check and r.returncode != 0:
            raise RuntimeError(f"solid-remote {args} failed ({r.returncode}): {r.stderr or r.stdout}")
        return r

    def ui_json(self):
        r = self.rc("ui", "json=1")
        data = json.loads(r.stdout)
        trees = data.get("trees") or []
        self.nodes = trees[0].get("nodes", []) if trees else []
        return self.nodes

    def visible_text_blob(self, nodes=None):
        if nodes is None:
            nodes = self.nodes
        parts = []
        for n in nodes:
            if n.get("role") == "button":
                if n.get("name"):
                    parts.append(n["name"])
            elif n.get("role") == "static_text":
                b = n.get("bounds") or [0, 0, 0, 0]
                if len(b) >= 3 and b[2] > 0 and n.get("name"):
                    parts.append(n["name"])
        return "\n".join(parts)

    def is_busy(self, nodes):
        blob = self.visible_text_blob(nodes)
        return bool(BUSY_RE.search(blob))

    def wait_until(self, desc, pred, poll=0.06):
        deadline = time.monotonic() + HANG_SECONDS
        last = None
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(f"{self.label}: app exited early with {self.proc.returncode}")
            nodes = self.ui_json()
            last = nodes
            res = pred(nodes)
            if res:
                return res
            time.sleep(poll)
        dump = self.extract_readings(last or [])
        raise TimeoutError(f"{self.label}: timed out waiting for {desc}; readings={json.dumps(dump, indent=2)}")

    def wait_settled(self, desc="settled", extra_pred=None):
        def ok(nodes):
            if self.is_busy(nodes):
                return False
            if extra_pred is not None and not extra_pred(nodes):
                return False
            return nodes
        self.wait_until(desc, ok)
        time.sleep(0.12)
        return self.wait_until(desc + " (confirm)", ok)

    def press_button(self, name):
        assert name not in FORBIDDEN_BUTTONS, f"Forbidden button {name!r}"
        nodes = self.ui_json()
        node = next(
            (n for n in nodes if n.get("role") == "button" and (n.get("name") == name or (n.get("name") or "").startswith(name + " ("))),
            None,
        )
        if node is None:
            btns = [n.get("name") for n in nodes if n.get("role") == "button" and n.get("name")]
            raise RuntimeError(f"{self.label}: button {name!r} not found in {btns}")
        res = self.rc("ui", "act", f"node={node['id']}", "press", "wait=1")
        if "handled:" not in res.stdout:
            raise RuntimeError(f"{self.label}: press button {name!r} not handled: {res.stdout}")

    def press_tree_row(self, name):
        nodes = self.ui_json()
        node = next(
            (
                n for n in nodes
                if n.get("role") == "button"
                and "object_list" in (n.get("path") or "")
                and (n.get("name") == name or (n.get("name") or "").startswith(name + " ("))
            ),
            None,
        )
        if node is None:
            rows = [n.get("name") for n in nodes if n.get("role") == "button" and "object_list" in (n.get("path") or "")]
            raise RuntimeError(f"{self.label}: tree row {name!r} not found in {rows}")
        res = self.rc("ui", "act", f"node={node['id']}", "press", "wait=1")
        if "handled:" not in res.stdout:
            raise RuntimeError(f"{self.label}: press row {name!r} not handled: {res.stdout}")
        self.wait_settled(f"select {name}")

    def click_xy(self, x, y, shift=False):
        ix, iy = int(round(x)), int(round(y))
        self.rc("mouse", "k=move", f"x={ix}", f"y={iy}", "wait=1")
        args = ["mouse", "k=click", f"x={ix}", f"y={iy}", "wait=1"]
        if shift:
            args.append("shift=1")
        self.rc(*args)

    def canvas_bounds(self):
        nodes = self.ui_json()
        n = next(n for n in nodes if n.get("role") == "canvas")
        return n["bounds"]

    def type_field_by_path_suffix(self, suffix, new_text):
        """N-364 compliant: find field by path suffix in json=1, replace full length, read back full text before Return."""
        nodes = self.ui_json()
        node = next((n for n in nodes if n.get("role") == "text_field" and (n.get("path") or "").endswith("." + suffix)), None)
        if node is None:
            flds = [(n.get("id"), n.get("path"), n.get("value")) for n in nodes if n.get("role") == "text_field"]
            raise RuntimeError(f"{self.label}: field .{suffix} not found in {flds}")
        old_val = node.get("value") or ""
        nid = node["id"]
        res = self.rc("ui", "type", f"node={nid}", f"t={new_text}", "from=0", f"to={len(old_val)}")
        if "handled:" not in res.stdout:
            raise RuntimeError(f"{self.label}: type into {suffix} ({nid}) not handled: {res.stdout}")
        # Read back whole text via json=1 before Return (N-364)
        after_nodes = self.ui_json()
        after = next((n for n in after_nodes if n.get("id") == nid), None)
        assert after is not None and (after.get("value") or "") == new_text, (
            f"{self.label}: N-364 readback mismatch on .{suffix}: got {after.get('value') if after else None!r}, want {new_text!r}"
        )
        self.rc("key", "c=ReturnKey", "wait=1")

    def save_doc(self):
        assert self.doc_path is not None
        self.press_button("Save")
        def saved(nodes):
            if self.is_busy(nodes):
                return False
            st = self.node_text(nodes, "status") or ""
            return ("Saved " in st and self.doc_path.name in st) or "No changes" in st
        self.wait_until("Save receipt", saved)
        self.wait_settled("post-save")

    def undo(self):
        self.press_button("Undo")
        self.wait_settled("after Undo")

    def redo(self):
        self.press_button("Redo")
        self.wait_settled("after Redo")

    def node_text(self, nodes, suffix):
        for n in nodes:
            if (n.get("path") or "").endswith("." + suffix):
                b = n.get("bounds") or [0, 0, 0, 0]
                if n.get("role") == "static_text" and len(b) >= 3 and b[2] == 0:
                    continue
                return n.get("name") or n.get("value") or n.get("text") or ""
        return ""

    def extract_readings(self, nodes=None):
        if nodes is None:
            nodes = self.ui_json()
        def get_any(suffix):
            for n in nodes:
                if (n.get("path") or "").endswith("." + suffix):
                    return n.get("name") or n.get("value") or n.get("text") or ""
            return ""
        picked_lines = [
            n.get("name") or ""
            for n in nodes
            if any(k in (n.get("name") or "") for k in ("edge picked:", "edges picked:", "Distance Point", "face picked:", "faces picked:"))
        ]
        tree_rows = [
            n.get("name") or ""
            for n in nodes
            if n.get("role") == "button" and "object_list" in (n.get("path") or "") and n.get("name")
        ]
        # Visible static_texts in property_scroll (excluding empty)
        prop_texts = [
            (n.get("path", "").split(".")[-1], n.get("name") or n.get("value") or "")
            for n in nodes
            if "property_scroll" in (n.get("path") or "")
            and (n.get("name") or n.get("value"))
            and (n.get("role") != "static_text" or (n.get("bounds") or [0, 0, 0, 0])[2] > 0)
        ]
        return {
            "status": get_any("status"),
            "size_heading": get_any("size_heading"),
            "selection_note": get_any("selection_note"),
            "measure": get_any("measure"),
            "build_state": get_any("build_state"),
            "picked_lines": picked_lines,
            "tree_rows": tree_rows,
            "prop_texts": prop_texts,
        }


@contextlib.contextmanager
def open_window(which: str, label: str, source_file: Path = None):
    home = REPORT_DIR / "runs" / f"{label}_{which}"
    if home.exists():
        shutil.rmtree(home)
    home.mkdir(parents=True)
    data_dir = home / "data"
    lock_dir = home / "locks"
    data_dir.mkdir()
    lock_dir.mkdir()
    doc_path = home / "part.solid"
    if source_file is not None:
        shutil.copyfile(source_file, doc_path)

    win = AppWindow(which, f"{label}_{which}", doc_path, home)
    env = dict(
        os.environ,
        MAKEPAD_HIDE_WINDOWS="1",
        MAKEPAD_WINDOW="1320x820@1",
        SOLID_DATA_DIR=str(data_dir),
        SOLID_LOCK_DIR=str(lock_dir),
        CARGO_BUILD_JOBS="4",
        RUST_TEST_THREADS="4",
    )
    with win.trace_path.open("w") as sink:
        win.proc = sp.Popen(
            [str(win.bin_dir / "solid"), "--remote", str(doc_path)],
            stdout=sink,
            stderr=sp.STDOUT,
            env=env,
        )
        try:
            deadline = time.monotonic() + HANG_SECONDS
            while time.monotonic() < deadline:
                if win.proc.poll() is not None:
                    raise RuntimeError(f"{win.label}: exited during startup with {win.proc.returncode}:\n{win.trace_path.read_text()[-1000:]}")
                txt = win.trace_path.read_text()
                if f"[makepad-remote] pid={win.proc.pid}" in txt:
                    r = win.rc("ui", "json=1", check=False)
                    if r.returncode == 0 and "3D view" in r.stdout:
                        break
                time.sleep(0.08)
            else:
                raise TimeoutError(f"{win.label}: timed out waiting for 3D view")
            win.wait_settled("initial open")
            yield win
        finally:
            if win.proc.poll() is None:
                win.rc("quit", check=False)
                win.proc.wait(timeout=HANG_SECONDS)
            rc_code = win.proc.returncode
            gone = sp.run(["pgrep", "-x", "solid"], text=True, capture_output=True)
            still = str(win.proc.pid) in gone.stdout.splitlines()
            log_line = f"{time.strftime('%Y-%m-%d %H:%M:%S')} {win.label} pid={win.proc.pid} exit={rc_code} pgrep_absent={not still}\n"
            with (REPORT_DIR / "windows.log").open("a") as lf:
                lf.write(log_line)
            assert not still, f"{win.label}: pid {win.proc.pid} still present in pgrep!"
            assert rc_code == 0, f"{win.label}: nonzero exit {rc_code}"
