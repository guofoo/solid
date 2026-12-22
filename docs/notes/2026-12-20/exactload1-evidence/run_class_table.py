#!/usr/bin/env python3
"""Run every binary in binary_paths.tsv once plainly and once at background priority (4 threads, one at a time)."""
import os
import re
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
ENV = os.environ.copy()
ENV["SOLID_TEST_HANG_SECONDS"] = HANG
ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)
PANIC_RE = re.compile(r"^----\s+(\S+)\s+stdout\s+----\n(.*?)(?=\n----\s|\nfailures:\n|\Z)", re.M | re.S)

# Load class_tests to know which test names are in our static class list
class_tests = set()
for ln in (OUT_DIR / "class_tests.tsv").read_text().splitlines()[1:]:
    cols = ln.split("\t")
    class_tests.add((cols[0], cols[1], cols[3]))

binaries = []
for ln in (OUT_DIR / "binary_paths.tsv").read_text().splitlines()[1:]:
    pkg, b, exe = ln.split("\t")
    binaries.append((pkg, b, exe))

def run_one(exe: str, cwd: Path, bg: bool):
    if bg:
        cmd = ["/usr/bin/time", "-l", "/usr/sbin/taskpolicy", "-b", exe, "--test-threads=4"]
    else:
        cmd = ["/usr/bin/time", "-l", exe, "--test-threads=4"]
    proc = subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True)
    m = TIME_RE.search(proc.stderr)
    real_s, user_s, sys_s = (float(m.group(1)), float(m.group(2)), float(m.group(3))) if m else (-1.0, -1.0, -1.0)
    cpu_s = user_s + sys_s if m else -1.0
    tests = {}
    order = []
    for tname, status in TEST_RE.findall(proc.stdout):
        tests[tname] = status
        order.append(tname)
    panics = {}
    for pm in PANIC_RE.finditer(proc.stdout):
        tname = pm.group(1)
        body = pm.group(2).strip()
        lines = [ln.strip() for ln in body.splitlines() if ln.strip() and not ln.strip().startswith("note:")]
        panics[tname] = " | ".join(lines)
    return {
        "exit": proc.returncode,
        "real": real_s,
        "user": user_s,
        "sys": sys_s,
        "cpu": cpu_s,
        "tests": tests,
        "order": order,
        "panics": panics,
        "stdout": proc.stdout,
        "stderr": proc.stderr,
    }

table_f = (OUT_DIR / "table.tsv").open("w")
table_f.write("binary\ttest\tin_class\tplain_result\tbg_result\treason\tplain_cpu_s\tbg_cpu_s\n")
table_f.flush()

bins_f = (OUT_DIR / "table_binaries.tsv").open("w")
bins_f.write("binary\ttests\tplain_exit\tbg_exit\tplain_failed\tbg_failed\tplain_real_s\tplain_cpu_s\tbg_real_s\tbg_cpu_s\n")
bins_f.flush()

log_f = (OUT_DIR / "class_runs.log").open("w")

total_red_plain = 0
total_red_bg = 0
red_rows = []

for idx, (pkg, b, exe) in enumerate(binaries, 1):
    crate = pkg.split("-")[1]
    cwd = WORKTREE / "crates" / crate
    label = f"{pkg}/{b}"

    p = run_one(exe, cwd, bg=False)
    g = run_one(exe, cwd, bg=True)

    log_f.write(f"=== [{idx}/{len(binaries)}] {label} PLAIN exit={p['exit']} cpu={p['cpu']:.2f}s real={p['real']:.2f}s ===\n")
    log_f.write(p["stdout"] + "\n" + p["stderr"] + "\n")
    log_f.write(f"=== [{idx}/{len(binaries)}] {label} BG exit={g['exit']} cpu={g['cpu']:.2f}s real={g['real']:.2f}s ===\n")
    log_f.write(g["stdout"] + "\n" + g["stderr"] + "\n")
    log_f.flush()

    all_tests = list(dict.fromkeys(p["order"] + g["order"]))
    pf = sum(1 for t in all_tests if p["tests"].get(t) == "FAILED")
    gf = sum(1 for t in all_tests if g["tests"].get(t) == "FAILED")
    total_red_plain += pf
    total_red_bg += gf

    bins_f.write(f"{label}\t{len(all_tests)}\t{p['exit']}\t{g['exit']}\t{pf}\t{gf}\t{p['real']:.2f}\t{p['cpu']:.2f}\t{g['real']:.2f}\t{g['cpu']:.2f}\n")
    bins_f.flush()

    for t in all_tests:
        pr = p["tests"].get(t, "MISSING")
        gr = g["tests"].get(t, "MISSING")
        # match module-qualified test name suffix against class_tests fn name
        short_t = t.split("::")[-1]
        in_c = "1" if (pkg, b, short_t) in class_tests else "0"
        reasons = []
        if pr == "FAILED":
            reasons.append("plain: " + p["panics"].get(t, "(no panic stdout)"))
        if gr == "FAILED":
            reasons.append("bg: " + g["panics"].get(t, "(no panic stdout)"))
        reason = " || ".join(reasons)
        table_f.write(f"{label}\t{t}\t{in_c}\t{pr}\t{gr}\t{reason}\t{p['cpu']:.2f}\t{g['cpu']:.2f}\n")
        if pr == "FAILED" or gr == "FAILED":
            red_rows.append((label, t, pr, gr, reason, p["cpu"], g["cpu"]))
    table_f.flush()

    status_tag = "RED!" if (pf or gf or p["exit"] != 0 or g["exit"] != 0) else "ok"
    print(f"[{idx:2d}/{len(binaries)}] {label:32s} tests={len(all_tests):2d} plain={p['exit']}({p['cpu']:6.2f}s) bg={g['exit']}({g['cpu']:6.2f}s) {status_tag}", flush=True)

table_f.close()
bins_f.close()
log_f.close()

print(f"\nDONE: {len(binaries)} binaries, plain_red={total_red_plain}, bg_red={total_red_bg}", flush=True)
for r in red_rows:
    print("  RED:", r[0], r[1], f"plain={r[2]} bg={r[3]}", r[4][:200], flush=True)
