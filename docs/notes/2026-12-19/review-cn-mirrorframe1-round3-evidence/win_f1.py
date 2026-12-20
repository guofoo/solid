#!/usr/bin/env python3
"""Open F1 damaged files in hidden windows of the trial and inspect status/volume/centre."""
import os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewN")
OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn/win-f1")
F1_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn/out/f1")
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
HANG = 90

OUT.mkdir(parents=True, exist_ok=True)
(OUT / "data").mkdir(exist_ok=True)
(OUT / "locks").mkdir(exist_ok=True)

ENV = dict(
    os.environ,
    MAKEPAD_HIDE_WINDOWS="1",
    MAKEPAD_WINDOW="1320x820@1",
    SOLID_DATA_DIR=str(OUT / "data"),
    SOLID_LOCK_DIR=str(OUT / "locks"),
)

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + HANG
    last = None
    while time.monotonic() < deadline:
        last = fn()
        if pred(last):
            return last
        time.sleep(0.08)
    raise AssertionError(f"waited {HANG}s for {desc}; last={str(last)[:300]}")

def run_remote(pid, *args):
    return subprocess.run([str(REMOTE), str(pid), *args], text=True, capture_output=True)

def inspect_file(label, fname, select_row, expect_refusal=False):
    src = F1_DIR / fname
    dst = OUT / fname
    dst.write_bytes(src.read_bytes())
    log_path = OUT / f"{label}.app.log"
    with log_path.open("w") as sink:
        p = subprocess.Popen([str(APP), "--remote", str(dst)], env=ENV, stdout=sink, stderr=sink)
        try:
            def ready():
                if p.poll() is not None:
                    raise AssertionError(f"{label} exited early with {p.poll()}")
                return run_remote(p.pid, "ui")
            wait_for(ready, lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
            # Wait for any initial exact geometry check to settle
            wait_for(
                lambda: run_remote(p.pid, "ui").stdout,
                lambda t: "checking exact geometry" not in t and "Rebuilding" not in t,
                "initial settle",
            )
            status_json = run_remote(p.pid, "ui", "find", "path=status", "json=1").stdout.strip()
            ui_open = run_remote(p.pid, "ui").stdout
            (OUT / f"{label}.open.ui.txt").write_text(ui_open)
            # Extract all quoted strings from status_json (name/value fields)
            st_names = re.findall(r'"name"\s*:\s*"([^"]*)"', status_json)
            vols, centres = [], []
            if not expect_refusal and select_row:
                # Select the root body row so Properties displays its exact volume & centre
                r = run_remote(p.pid, "ui", "act", f'q=role=button name="{select_row}"', "press", "wait=1")
                if "handled:" not in r.stdout:
                    # Try fallback: list tree buttons
                    print(f"  WARN {label}: could not press {select_row}: {r.stdout.strip()}", flush=True)
                else:
                    ui_sel = wait_for(
                        lambda: run_remote(p.pid, "ui").stdout,
                        lambda t: "checking exact geometry" not in t and "mm3" in t,
                        f"volume after selecting {select_row}",
                    )
                    (OUT / f"{label}.sel.ui.txt").write_text(ui_sel)
                    vols = re.findall(r'"([^"]*mm3[^"]*)"', ui_sel)
                    centres = re.findall(r'"([^"]*centre[^"]*)"', ui_sel)
            # Also capture full status/notice lines from open ui
            open_notices = re.findall(r'"([^"]*(?:could not be read|damaged|is gone|needs a name|uses its saved|uses its stored)[^"]*)"', ui_open)
            print(f"WIN_F1\t{label}\tstatus={st_names}\tnotices={open_notices}\tvols={vols[:2]}\tcentres={centres[:2]}", flush=True)
        finally:
            if p.poll() is None:
                run_remote(p.pid, "quit")
                p.wait()
            print(f"WIN_F1_EXIT\t{label}\tpid={p.pid}\texit={p.poll()}", flush=True)

cases = [
    ("C-cut-6", "C-Extrude--cut-inner-6.solid.unchecked", "Union 2", False),
    ("C-cut-7", "C-Extrude--cut-outer-7.solid.unchecked", "Union 2", False),
    ("C-Hole-cut-6", "C-Hole--cut-inner-6.solid.unchecked", "Hole 1", False),
    ("G-4-5-6", "G-Extrude--with-drill-point-4-5-6.solid.unchecked", "Union 1", False),
    ("C-Plane-cut-6", "C-Plane--cut-inner-6.solid.unchecked", None, True),
    ("C-reversed-7-6", "C-Extrude--reversed-7-6.solid.unchecked", "Union 2", False),
    ("C-field-removed", "C-Extrude--field-removed.solid.unchecked", "Union 2", False),
]

for label, fname, row, refuse in cases:
    inspect_file(label, fname, row, refuse)
