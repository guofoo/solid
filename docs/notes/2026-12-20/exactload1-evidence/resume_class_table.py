#!/usr/bin/env python3
"""Resume class binaries 21..56 on tree eed3b512 with ulimit -t 3600, loadavg columns, and live row writing."""
import os
import re
import shutil
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")
TREE = "eed3b512"

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
ENV = os.environ.copy()
ENV["SOLID_TEST_HANG_SECONDS"] = HANG
ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)
PANIC_RE = re.compile(r"^----\s+(\S+)\s+stdout\s+----\n(.*?)(?=\n----\s|\nfailures:\n|\Z)", re.M | re.S)

def now_str() -> str:
    return subprocess.run(["date"], capture_output=True, text=True).stdout.strip()

def loadavg() -> tuple[str, str, str]:
    out = subprocess.run(["sysctl", "-n", "vm.loadavg"], capture_output=True, text=True).stdout.strip()
    nums = re.findall(r"[0-9]+(?:\.[0-9]+)?", out)
    if len(nums) >= 3:
        return nums[0], nums[1], nums[2]
    return "-", "-", "-"

# Preserve backups of yesterday's 1..20 files
table_path = OUT_DIR / "table.tsv"
bins_path = OUT_DIR / "table_binaries.tsv"
bak_table = OUT_DIR / "table_2026-12-19_1to20.tsv"
bak_bins = OUT_DIR / "table_binaries_2026-12-19_1to20.tsv"

if not bak_table.exists():
    shutil.copy2(table_path, bak_table)
if not bak_bins.exists():
    shutil.copy2(bins_path, bak_bins)

# Upgrade header/rows of table.tsv and table_binaries.tsv from yesterday's backups if not yet upgraded
old_table_lines = bak_table.read_text().splitlines()
old_bins_lines = bak_bins.read_text().splitlines()

already_done = set()
new_table_rows = [
    "binary\ttest\tin_class\ttree\tplain_result\tbg_result\treason\tplain_cpu_s\tbg_cpu_s\tplain_load1\tplain_load5\tplain_load15\tbg_load1\tbg_load5\tbg_load15"
]
for ln in old_table_lines[1:]:
    cols = ln.split("\t")
    # old: binary, test, in_class, plain_result, bg_result, reason, plain_cpu_s, bg_cpu_s
    already_done.add(cols[0])
    new_table_rows.append("\t".join([
        cols[0], cols[1], cols[2], f"{TREE}(2026-12-19)",
        cols[3], cols[4], cols[5], cols[6], cols[7],
        "-", "-", "-", "-", "-", "-"
    ]))
table_path.write_text("\n".join(new_table_rows) + "\n")

new_bins_rows = [
    "binary\ttree\ttests\tplain_exit\tbg_exit\tplain_failed\tbg_failed\tplain_real_s\tplain_cpu_s\tbg_real_s\tbg_cpu_s\tplain_load1\tplain_load5\tplain_load15\tbg_load1\tbg_load5\tbg_load15"
]
for ln in old_bins_lines[1:]:
    cols = ln.split("\t")
    new_bins_rows.append("\t".join([
        cols[0], f"{TREE}(2026-12-19)", *cols[1:],
        "-", "-", "-", "-", "-", "-"
    ]))
bins_path.write_text("\n".join(new_bins_rows) + "\n")

class_tests = set()
for ln in (OUT_DIR / "class_tests.tsv").read_text().splitlines()[1:]:
    cols = ln.split("\t")
    class_tests.add((cols[0], cols[1], cols[3]))

binaries = []
for ln in (OUT_DIR / "binary_paths.tsv").read_text().splitlines()[1:]:
    pkg, b, exe = ln.split("\t")
    binaries.append((pkg, b, exe))

live_path = OUT_DIR / "runs_live.tsv"
live_header = "binary\tmode\ttree\tstarted_at\tload1\tload5\tload15\tended_at\texit\treal_s\tcpu_s\tpassed\tfailed\tignored\tstatus"
live_lines = [live_header]
live_path.write_text(live_header + "\n")

def flush_live():
    live_path.write_text("\n".join(live_lines) + "\n")

def run_one(label: str, exe: str, cwd: Path, bg: bool):
    mode = "bg" if bg else "plain"
    l1, l5, l15 = loadavg()
    started = now_str()
    live_lines.append(f"{label}\t{mode}\t{TREE}\t{started}\t{l1}\t{l5}\t{l15}\t-\t-\t-\t-\t-\t-\t-\tRUNNING")
    flush_live()

    inner = ["/usr/sbin/taskpolicy", "-b", exe, "--test-threads=4"] if bg else [exe, "--test-threads=4"]
    cmd = ["/usr/bin/time", "-l", "/bin/sh", "-c", "ulimit -t 3600; exec \"$@\"", "_", *inner]
    proc = subprocess.run(cmd, cwd=cwd, env=ENV, capture_output=True, text=True)
    ended = now_str()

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

    n_ok = sum(1 for v in tests.values() if v == "ok")
    n_fail = sum(1 for v in tests.values() if v == "FAILED")
    n_ign = sum(1 for v in tests.values() if v == "ignored")
    live_lines[-1] = f"{label}\t{mode}\t{TREE}\t{started}\t{l1}\t{l5}\t{l15}\t{ended}\t{proc.returncode}\t{real_s:.2f}\t{cpu_s:.2f}\t{n_ok}\t{n_fail}\t{n_ign}\tDONE"
    flush_live()

    return {
        "exit": proc.returncode, "real": real_s, "user": user_s, "sys": sys_s, "cpu": cpu_s,
        "load": (l1, l5, l15), "tests": tests, "order": order, "panics": panics,
        "stdout": proc.stdout, "stderr": proc.stderr,
    }

table_f = table_path.open("a")
bins_f = bins_path.open("a")
log_f = (OUT_DIR / "class_runs_2026-12-20.log").open("w")

red_rows = []
for idx, (pkg, b, exe) in enumerate(binaries, 1):
    label = f"{pkg}/{b}"
    if label in already_done:
        continue
    crate = pkg.split("-")[1]
    cwd = WORKTREE / "crates" / crate

    p = run_one(label, exe, cwd, bg=False)
    g = run_one(label, exe, cwd, bg=True)

    log_f.write(f"=== [{idx}/{len(binaries)}] {label} PLAIN load={p['load']} exit={p['exit']} cpu={p['cpu']:.2f}s real={p['real']:.2f}s ===\n")
    log_f.write(p["stdout"] + "\n" + p["stderr"] + "\n")
    log_f.write(f"=== [{idx}/{len(binaries)}] {label} BG load={g['load']} exit={g['exit']} cpu={g['cpu']:.2f}s real={g['real']:.2f}s ===\n")
    log_f.write(g["stdout"] + "\n" + g["stderr"] + "\n")
    log_f.flush()

    all_tests = list(dict.fromkeys(p["order"] + g["order"]))
    pf = sum(1 for t in all_tests if p["tests"].get(t) == "FAILED")
    gf = sum(1 for t in all_tests if g["tests"].get(t) == "FAILED")

    bins_f.write(
        f"{label}\t{TREE}\t{len(all_tests)}\t{p['exit']}\t{g['exit']}\t{pf}\t{gf}\t"
        f"{p['real']:.2f}\t{p['cpu']:.2f}\t{g['real']:.2f}\t{g['cpu']:.2f}\t"
        f"{p['load'][0]}\t{p['load'][1]}\t{p['load'][2]}\t{g['load'][0]}\t{g['load'][1]}\t{g['load'][2]}\n"
    )
    bins_f.flush()

    for t in all_tests:
        pr = p["tests"].get(t, "MISSING")
        gr = g["tests"].get(t, "MISSING")
        short_t = t.split("::")[-1]
        in_c = "1" if (pkg, b, short_t) in class_tests else "0"
        reasons = []
        if pr == "FAILED":
            reasons.append("plain: " + p["panics"].get(t, "(no panic stdout)"))
        if gr == "FAILED":
            reasons.append("bg: " + g["panics"].get(t, "(no panic stdout)"))
        if p["exit"] != 0 and pr != "FAILED":
            reasons.append(f"plain_exit={p['exit']}")
        if g["exit"] != 0 and gr != "FAILED":
            reasons.append(f"bg_exit={g['exit']}")
        reason = " || ".join(reasons)
        table_f.write(
            f"{label}\t{t}\t{in_c}\t{TREE}\t{pr}\t{gr}\t{reason}\t{p['cpu']:.2f}\t{g['cpu']:.2f}\t"
            f"{p['load'][0]}\t{p['load'][1]}\t{p['load'][2]}\t{g['load'][0]}\t{g['load'][1]}\t{g['load'][2]}\n"
        )
        if pr != "ok" or gr != "ok" or pr != gr:
            red_rows.append((label, t, pr, gr, reason))
    table_f.flush()

    tag = "RED!" if (pf or gf or p["exit"] != 0 or g["exit"] != 0) else "ok"
    print(f"[{idx:2d}/{len(binaries)}] {label:34s} tests={len(all_tests):2d} plain={p['exit']}({p['cpu']:6.2f}s L5={p['load'][1]}) bg={g['exit']}({g['cpu']:6.2f}s L5={g['load'][1]}) {tag}", flush=True)

table_f.close()
bins_f.close()
log_f.close()

print(f"\nCOMPLETED 21..56 on {TREE}. Non-ok / differing rows in 21..56: {len(red_rows)}", flush=True)
for r in red_rows:
    print("  DIFF/RED:", r[0], r[1], f"plain={r[2]} bg={r[3]}", r[4][:220], flush=True)
