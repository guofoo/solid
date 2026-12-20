#!/usr/bin/env python3
"""Verify sq20_r30 changelog sentence on today's main (87ddeb55) and trial (b4a50a95)."""
from pathlib import Path
import sys
sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/second")
from run_windows import run_window, MAIN_ROOT, TRIAL_ROOT

p = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/parts/sq20_r30.solid.unchecked")
for btag, root in [("main", MAIN_ROOT), ("trial", TRIAL_ROOT)]:
    res = run_window(root, btag, p, "Sweep 1", allow_refusal=False)
    print(f"sq20_r30 [{btag:5s}] pid={res['pid']} | {' || '.join(res['measures'])}")
