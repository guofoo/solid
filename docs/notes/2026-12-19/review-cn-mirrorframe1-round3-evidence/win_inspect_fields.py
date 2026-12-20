#!/usr/bin/env python3
"""Inspect Mirror 1 and Linear Pattern 1 panel text_fields (json=1) to verify exact field layout."""
import json, os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewN")
OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn/win-probe")
STOCKS = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn/kinds-stocks")
APP = ROOT / "target/release/solid"
REMOTE = ROOT / "target/release/solid-remote"
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "data").mkdir(exist_ok=True)
(OUT / "locks").mkdir(exist_ok=True)
ENV = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_WINDOW="1320x820@1",
           SOLID_DATA_DIR=str(OUT / "data"), SOLID_LOCK_DIR=str(OUT / "locks"))

def wait_for(fn, pred, desc):
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        v = fn()
        if pred(v): return v
        time.sleep(0.08)
    raise AssertionError(f"waited for {desc}")

def rc(pid, *a):
    return subprocess.run([str(REMOTE), str(pid), *a], text=True, capture_output=True)

for fname, btn in [("ExtrudeUntil-Mirror.solid", "Mirror 1"), ("DeferredRepeat-Mirror.solid", "Mirror 1"), ("ExtrudeUntil-Pattern.solid", "Linear Pattern 1"), ("DeferredRepeat-Pattern.solid", "Linear Pattern 1")]:
    dst = OUT / fname
    dst.write_bytes((STOCKS / fname).read_bytes())
    with (OUT / f"{fname}.log").open("w") as sink:
        p = subprocess.Popen([str(APP), "--remote", str(dst)], env=ENV, stdout=sink, stderr=sink)
        try:
            wait_for(lambda: rc(p.pid, "ui"), lambda r: r.returncode == 0 and "3D view" in r.stdout, "3D view")
            rc(p.pid, "ui", "act", f'q=role=button name="{btn}"', "press", "wait=1")
            time.sleep(0.2)
            print(f"=== {fname} ({btn}) ===")
            print(rc(p.pid, "ui", "find", "role=text_field", "json=1").stdout)
        finally:
            if p.poll() is None:
                rc(p.pid, "quit")
                p.wait()
