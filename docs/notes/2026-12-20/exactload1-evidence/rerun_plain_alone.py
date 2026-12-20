#!/usr/bin/env python3
"""Run each test whose plain != ok or plain != bg (plus replay bg #3 red) alone, plainly, on eed3b512."""
import os
import re
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")
EXE = str(WORKTREE / "target/release/build/solid-model/e9d6c0fea388e50b/out/exact_profiles-e9d6c0fea388e50b")
CWD = WORKTREE / "crates/model"
TREE = "eed3b512"

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
ENV = os.environ.copy()
ENV["SOLID_TEST_HANG_SECONDS"] = HANG
ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)

TESTS = [
    "the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them",
    "the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact",
    "the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo",
    "turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it",
]

def now_str():
    return subprocess.run(["date"], capture_output=True, text=True).stdout.strip()

def loadavg():
    out = subprocess.run(["sysctl", "-n", "vm.loadavg"], capture_output=True, text=True).stdout.strip()
    nums = re.findall(r"[0-9]+(?:\.[0-9]+)?", out)
    return (nums[0], nums[1], nums[2]) if len(nums) >= 3 else ("-", "-", "-")

out_path = OUT_DIR / "plain_reruns.tsv"
lines = ["binary\ttest\ttree\tstarted_at\tload1\tload5\tload15\tended_at\texit\tresult\treal_s\tcpu_s\treason"]
out_path.write_text("\n".join(lines) + "\n")

for t in TESTS:
    l1, l5, l15 = loadavg()
    started = now_str()
    lines.append(f"solid-model/exact_profiles\t{t}\t{TREE}\t{started}\t{l1}\t{l5}\t{l15}\t-\t-\tRUNNING\t-\t-\t")
    out_path.write_text("\n".join(lines) + "\n")

    cmd = ["/usr/bin/time", "-l", "/bin/sh", "-c", "ulimit -t 3600; exec \"$@\"", "_", EXE, "--exact", t, "--test-threads=1"]
    proc = subprocess.run(cmd, cwd=CWD, env=ENV, capture_output=True, text=True)
    ended = now_str()
    m = TIME_RE.search(proc.stderr)
    real_s, user_s, sys_s = (float(m.group(1)), float(m.group(2)), float(m.group(3))) if m else (-1.0, -1.0, -1.0)
    cpu_s = user_s + sys_s if m else -1.0
    tm = TEST_RE.search(proc.stdout)
    res = tm.group(2) if tm else f"EXIT_{proc.returncode}"
    reason = ""
    if res != "ok":
        reason = " | ".join(ln.strip() for ln in proc.stdout.splitlines() if "panicked" in ln or "about " in ln)
    lines[-1] = f"solid-model/exact_profiles\t{t}\t{TREE}\t{started}\t{l1}\t{l5}\t{l15}\t{ended}\t{proc.returncode}\t{res}\t{real_s:.2f}\t{cpu_s:.2f}\t{reason}"
    out_path.write_text("\n".join(lines) + "\n")
    print(f"{t}: {res} exit={proc.returncode} cpu={cpu_s:.2f}s real={real_s:.2f}s load=({l1},{l5},{l15}) {reason}", flush=True)
