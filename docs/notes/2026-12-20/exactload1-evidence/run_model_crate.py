#!/usr/bin/env python3
"""Run solid-model whole crate (--release --offline --no-fail-fast, 4 jobs/threads) inside ulimit -t 3600."""
import os
import re
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")

ENV = os.environ.copy()
ENV["CARGO_BUILD_JOBS"] = "4"
ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
SUMMARY_RE = re.compile(r"test result:\s+\S+\.\s+(\d+)\s+passed;\s+(\d+)\s+failed;\s+(\d+)\s+ignored;")

def now_str():
    return subprocess.run(["date"], capture_output=True, text=True).stdout.strip()

def loadavg():
    out = subprocess.run(["sysctl", "-n", "vm.loadavg"], capture_output=True, text=True).stdout.strip()
    nums = re.findall(r"[0-9]+(?:\.[0-9]+)?", out)
    return (nums[0], nums[1], nums[2]) if len(nums) >= 3 else ("-", "-", "-")

tsv = OUT_DIR / "stage2_runs.tsv"
header = "run\tstarted_at\tload1\tload5\tload15\tended_at\texit\ttargets\tpassed\tfailed\tignored\treal_s\tcpu_s\tstatus"
l1, l5, l15 = loadavg()
st = now_str()
tsv.write_text(f"{header}\nsolid-model whole crate\t{st}\t{l1}\t{l5}\t{l15}\t-\t-\t-\t-\t-\t-\t-\t-\tRUNNING\n")

cmd = [
    "/usr/bin/time", "-l", "/bin/sh", "-c",
    "ulimit -t 3600; exec cargo test --release --offline -p solid-model --no-fail-fast -- --test-threads=4"
]
p = subprocess.run(cmd, cwd=WORKTREE, env=ENV, capture_output=True, text=True)
en = now_str()

(OUT_DIR / "model_whole_crate.log").write_text(
    f"started={st} ended={en} load=({l1},{l5},{l15}) exit={p.returncode}\n"
    f"--- STDOUT ---\n{p.stdout}\n--- STDERR ---\n{p.stderr}\n"
)

m = TIME_RE.search(p.stderr)
real_s, cpu_s = (float(m.group(1)), float(m.group(2)) + float(m.group(3))) if m else (-1.0, -1.0)

targets = 0
passed = failed = ignored = 0
for sm in SUMMARY_RE.finditer(p.stdout):
    targets += 1
    passed += int(sm.group(1))
    failed += int(sm.group(2))
    ignored += int(sm.group(3))

status = "PASS" if p.returncode == 0 and failed == 0 else "FAIL"
tsv.write_text(
    f"{header}\n"
    f"solid-model whole crate\t{st}\t{l1}\t{l5}\t{l15}\t{en}\t{p.returncode}\t{targets}\t{passed}\t{failed}\t{ignored}\t{real_s:.2f}\t{cpu_s:.2f}\t{status}\n"
)
print(f"solid-model whole crate: {status} exit={p.returncode} targets={targets} passed={passed} failed={failed} ignored={ignored} real={real_s:.2f}s cpu={cpu_s:.2f}s load=({l1},{l5},{l15})", flush=True)
if failed > 0 or p.returncode != 0:
    for ln in p.stdout.splitlines():
        if "FAILED" in ln or "panicked" in ln:
            print(" ", ln, flush=True)
