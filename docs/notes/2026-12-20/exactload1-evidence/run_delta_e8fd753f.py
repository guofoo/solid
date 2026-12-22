#!/usr/bin/env python3
"""Build and run the 13 new/changed class binaries on today's main (e8fd753f), plain and bg, inside ulimit -t 3600."""
import json
import os
import re
import subprocess
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")
TREE = "e8fd753f"

TARGETS = {
    "solid-model": [
        "copywords",
        "imported_step",
        "loftnames",
        "projection_history",
        "round_part_dimensions",
        "sweep_measures",
    ],
    "solid-engine": [
        "copy_names",
        "curved_wall_volumes",
        "edge_members",
        "exact",
        "finish",
        "hole_profiles",
        "repeat_seed",
    ],
}

HANG = (WORKTREE / "tools/gate/hang-seconds").read_text().strip()
BUILD_ENV = os.environ.copy()
BUILD_ENV["CARGO_BUILD_JOBS"] = "4"
BUILD_ENV["RUST_TEST_THREADS"] = "4"

RUN_ENV = os.environ.copy()
RUN_ENV["SOLID_TEST_HANG_SECONDS"] = HANG
RUN_ENV["RUST_TEST_THREADS"] = "4"

TIME_RE = re.compile(r"^\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys\s*$", re.M)
TEST_RE = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)\s*$", re.M)
PANIC_RE = re.compile(r"^----\s+(\S+)\s+stdout\s+----\n(.*?)(?=\n----\s|\nfailures:\n|\Z)", re.M | re.S)

def now_str():
    return subprocess.run(["date"], capture_output=True, text=True).stdout.strip()

def loadavg():
    out = subprocess.run(["sysctl", "-n", "vm.loadavg"], capture_output=True, text=True).stdout.strip()
    nums = re.findall(r"[0-9]+(?:\.[0-9]+)?", out)
    return (nums[0], nums[1], nums[2]) if len(nums) >= 3 else ("-", "-", "-")

# 1. Build only the 13 binaries
built = []
for pkg in ["solid-model", "solid-engine"]:
    cmd = ["cargo", "test", "--release", "--offline", "-p", pkg, "--no-run", "--message-format=json"]
    for b in TARGETS[pkg]:
        cmd.extend(["--test", b])
    print(f"Building {len(TARGETS[pkg])} delta binaries for {pkg} on {TREE}...", flush=True)
    proc = subprocess.run(cmd, cwd=WORKTREE, env=BUILD_ENV, capture_output=True, text=True)
    if proc.returncode != 0:
        print(proc.stderr, flush=True)
        raise SystemExit(proc.returncode)
    found = {}
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") == "compiler-artifact" and msg.get("executable"):
            t = msg.get("target", {})
            if "test" in t.get("kind", []):
                found[t["name"]] = msg["executable"]
    for b in TARGETS[pkg]:
        built.append((pkg, b, found[b]))

print(f"Built {len(built)} delta binaries.", flush=True)

# Load class_tests
class_tests = set()
for ln in (OUT_DIR / "class_tests.tsv").read_text().splitlines()[1:]:
    cols = ln.split("\t")
    class_tests.add((cols[0], cols[1], cols[3]))

live_path = OUT_DIR / "runs_live.tsv"
live_lines = live_path.read_text().splitlines()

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
    proc = subprocess.run(cmd, cwd=cwd, env=RUN_ENV, capture_output=True, text=True)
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

table_f = (OUT_DIR / "table.tsv").open("a")
bins_f = (OUT_DIR / "table_binaries.tsv").open("a")
log_f = (OUT_DIR / "delta_e8fd753f.log").open("w")

red_rows = []
for idx, (pkg, b, exe) in enumerate(built, 1):
    label = f"{pkg}/{b}"
    crate = pkg.split("-")[1]
    cwd = WORKTREE / "crates" / crate

    p = run_one(label, exe, cwd, bg=False)
    g = run_one(label, exe, cwd, bg=True)

    log_f.write(f"=== [{idx}/{len(built)}] {label} PLAIN ({TREE}) load={p['load']} exit={p['exit']} cpu={p['cpu']:.2f}s ===\n")
    log_f.write(p["stdout"] + "\n" + p["stderr"] + "\n")
    log_f.write(f"=== [{idx}/{len(built)}] {label} BG ({TREE}) load={g['load']} exit={g['exit']} cpu={g['cpu']:.2f}s ===\n")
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
        reason = " || ".join(reasons)
        table_f.write(
            f"{label}\t{t}\t{in_c}\t{TREE}\t{pr}\t{gr}\t{reason}\t{p['cpu']:.2f}\t{g['cpu']:.2f}\t"
            f"{p['load'][0]}\t{p['load'][1]}\t{p['load'][2]}\t{g['load'][0]}\t{g['load'][1]}\t{g['load'][2]}\n"
        )
        if pr != "ok" or gr != "ok" or pr != gr:
            red_rows.append((label, t, pr, gr, reason))
    table_f.flush()

    tag = "RED!" if (pf or gf or p["exit"] != 0 or g["exit"] != 0) else "ok"
    print(f"[{idx:2d}/{len(built)}] {label:34s} tests={len(all_tests):2d} plain={p['exit']}({p['cpu']:6.2f}s L5={p['load'][1]}) bg={g['exit']}({g['cpu']:6.2f}s L5={g['load'][1]}) {tag}", flush=True)

table_f.close()
bins_f.close()
log_f.close()
print(f"\nDELTA DONE on {TREE}: {len(built)} binaries, red/diff={len(red_rows)}", flush=True)
for r in red_rows:
    print("  RED/DIFF:", r, flush=True)
