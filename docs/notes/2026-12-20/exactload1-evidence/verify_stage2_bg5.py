#!/usr/bin/env python3
"""Build exact_profiles, round_part_dimensions, named_files and run each 5/5 at background priority inside ulimit -t 3600."""
import json
import os
import re
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")
TARGETS = ["exact_profiles", "round_part_dimensions", "named_files"]

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
BUILD_ENV = os.environ.copy()
BUILD_ENV["CARGO_BUILD_JOBS"] = "4"
BUILD_ENV["RUST_TEST_THREADS"] = "4"

RUN_ENV = os.environ.copy()
RUN_ENV["SOLID_TEST_HANG_SECONDS"] = HANG
RUN_ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)

def now_str():
    return subprocess.run(["date"], capture_output=True, text=True).stdout.strip()

def loadavg():
    out = subprocess.run(["sysctl", "-n", "vm.loadavg"], capture_output=True, text=True).stdout.strip()
    nums = re.findall(r"[0-9]+(?:\.[0-9]+)?", out)
    return (nums[0], nums[1], nums[2]) if len(nums) >= 3 else ("-", "-", "-")

cmd = ["cargo", "test", "--release", "--offline", "-p", "solid-model", "--no-run", "--message-format=json"]
for t in TARGETS:
    cmd.extend(["--test", t])
proc = subprocess.run(cmd, cwd=WORKTREE, env=BUILD_ENV, capture_output=True, text=True)
if proc.returncode != 0:
    print(proc.stderr, flush=True)
    raise SystemExit(proc.returncode)

exes = {}
for ln in proc.stdout.splitlines():
    try:
        m = json.loads(ln)
    except json.JSONDecodeError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("executable") and "test" in m.get("target", {}).get("kind", []):
        exes[m["target"]["name"]] = m["executable"]

tsv = OUT_DIR / "stage2_bg5.tsv"
lines = ["binary\trun\tstarted_at\tload1\tload5\tload15\tended_at\texit\tpassed\tfailed\tignored\treal_s\tcpu_s\tstatus"]
tsv.write_text("\n".join(lines) + "\n")
log_f = (OUT_DIR / "stage2_bg5.log").open("w")

any_fail = False
for t in TARGETS:
    exe = exes[t]
    for run_idx in range(1, 6):
        l1, l5, l15 = loadavg()
        st = now_str()
        lines.append(f"solid-model/{t}\t{run_idx}\t{st}\t{l1}\t{l5}\t{l15}\t-\t-\t-\t-\t-\t-\t-\tRUNNING")
        tsv.write_text("\n".join(lines) + "\n")

        run_cmd = ["/usr/bin/time", "-l", "/bin/sh", "-c", "ulimit -t 3600; exec \"$@\"", "_", "/usr/sbin/taskpolicy", "-b", exe, "--test-threads=4"]
        p = subprocess.run(run_cmd, cwd=WORKTREE / "crates/model", env=RUN_ENV, capture_output=True, text=True)
        en = now_str()

        log_f.write(f"=== solid-model/{t} bg #{run_idx} load=({l1},{l5},{l15}) exit={p.returncode} ===\n")
        log_f.write(p.stdout + "\n" + p.stderr + "\n")
        log_f.flush()

        m = TIME_RE.search(p.stderr)
        real_s, cpu_s = (float(m.group(1)), float(m.group(2)) + float(m.group(3))) if m else (-1.0, -1.0)
        tests = TEST_RE.findall(p.stdout)
        passed = sum(1 for _, s in tests if s == "ok")
        failed = sum(1 for _, s in tests if s == "FAILED")
        ignored = sum(1 for _, s in tests if s == "ignored")
        status = "PASS" if p.returncode == 0 and failed == 0 else "FAIL"
        if status != "PASS":
            any_fail = True
        lines[-1] = f"solid-model/{t}\t{run_idx}\t{st}\t{l1}\t{l5}\t{l15}\t{en}\t{p.returncode}\t{passed}\t{failed}\t{ignored}\t{real_s:.2f}\t{cpu_s:.2f}\t{status}"
        tsv.write_text("\n".join(lines) + "\n")
        print(f"solid-model/{t:22s} bg #{run_idx}: {status} exit={p.returncode} ok={passed} fail={failed} real={real_s:.2f}s cpu={cpu_s:.2f}s L5={l5}", flush=True)

log_f.close()
if any_fail:
    raise SystemExit(1)
print("ALL 3 REPAIRED BINARIES GREEN 5/5 AT BACKGROUND PRIORITY!", flush=True)
