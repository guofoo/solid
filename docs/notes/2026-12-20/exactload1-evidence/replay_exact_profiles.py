#!/usr/bin/env python3
import os
import re
import subprocess
import sys
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
BIN = WORKTREE / "target/release/build/solid-model/e9d6c0fea388e50b/out/exact_profiles-e9d6c0fea388e50b"
CWD = WORKTREE / "crates/model"
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")
LOG = OUT_DIR / "exact_profiles_replay.log"
TSV = OUT_DIR / "exact_profiles_replay.tsv"

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
ENV = os.environ.copy()
ENV["SOLID_TEST_HANG_SECONDS"] = HANG
ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)
PANIC_RE = re.compile(r"^----\s+(\S+)\s+stdout\s+----\n(.*?)(?=\n----\s|\nfailures:\n|\Z)", re.M | re.S)

rows = []
with LOG.open("w") as log:
    for mode in ["plain", "bg"]:
        for run_idx in range(1, 6):
            if mode == "plain":
                cmd = ["/usr/bin/time", "-l", str(BIN), "--test-threads=4"]
            else:
                cmd = ["/usr/bin/time", "-l", "/usr/sbin/taskpolicy", "-b", str(BIN), "--test-threads=4"]
            proc = subprocess.run(cmd, cwd=CWD, env=ENV, capture_output=True, text=True)
            log.write(f"=== {mode} run {run_idx} exit={proc.returncode} ===\n")
            log.write("--- STDOUT ---\n")
            log.write(proc.stdout)
            log.write("\n--- STDERR ---\n")
            log.write(proc.stderr)
            log.write("\n")
            log.flush()

            m = TIME_RE.search(proc.stderr)
            real_s, user_s, sys_s = (float(m.group(1)), float(m.group(2)), float(m.group(3))) if m else (-1.0, -1.0, -1.0)
            cpu_s = user_s + sys_s if m else -1.0

            panics = {}
            for pm in PANIC_RE.finditer(proc.stdout):
                tname = pm.group(1)
                body = pm.group(2).strip()
                lines = [ln.strip() for ln in body.splitlines() if ln.strip() and not ln.strip().startswith("note:")]
                panics[tname] = " | ".join(lines)

            tests = TEST_RE.findall(proc.stdout)
            for tname, status in tests:
                reason = panics.get(tname, "") if status == "FAILED" else ""
                rows.append((mode, str(run_idx), str(proc.returncode), tname, status, f"{real_s:.2f}", f"{user_s:.2f}", f"{sys_s:.2f}", f"{cpu_s:.2f}", reason))

            failed_list = [t for t, s in tests if s == "FAILED"]
            print(f"{mode} #{run_idx}: exit={proc.returncode} tests={len(tests)} failed={len(failed_list)} cpu={cpu_s:.2f}s (user={user_s:.2f} sys={sys_s:.2f} real={real_s:.2f}) {failed_list}", flush=True)

with TSV.open("w") as f:
    f.write("mode\trun\texit\ttest\tstatus\treal_s\tuser_s\tsys_s\tcpu_s\treason\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
