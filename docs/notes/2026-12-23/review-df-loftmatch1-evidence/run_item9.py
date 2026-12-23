import os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df")
SHELL_RS = ROOT / "crates/engine/src/shell.rs"
ORIG = SHELL_RS.read_text()

ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

def restore():
    subprocess.run(["git", "checkout", "--", "crates/engine/src/shell.rs"], cwd=ROOT, check=True)
    assert SHELL_RS.read_text() == ORIG, "shell.rs did not restore cleanly!"

def run_loft_shells(tag: str, extra_args=()):
    ts = subprocess.run(["date"], text=True, capture_output=True).stdout.strip()
    cmd = ["/usr/bin/time", "-p", "cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "loft_shells", *extra_args]
    t0 = time.monotonic()
    r = subprocess.run(cmd, cwd=ROOT, env=ENV, text=True, capture_output=True)
    dt = time.monotonic() - t0
    out = r.stdout + "\n--- STDERR ---\n" + r.stderr
    (DIR / f"item9_{tag}.log").write_text(out)
    # Extract test result line, time -p lines, and panic lines
    summary = [ln for ln in r.stdout.splitlines() if ln.startswith("test result:") or "FAILED" in ln or "panicked at" in ln]
    panics = []
    lines = r.stdout.splitlines()
    for i, ln in enumerate(lines):
        if "panicked at" in ln:
            panics.append(ln)
            if i + 1 < len(lines):
                panics.append("  " + lines[i + 1])
            if i + 2 < len(lines) and lines[i + 2].strip():
                panics.append("  " + lines[i + 2])
    times = [ln for ln in r.stderr.splitlines() if ln.startswith(("real ", "user ", "sys "))]
    print(f"=== {tag} | start={ts} | exit={r.returncode} | wall={dt:.2f}s | {' '.join(times)} ===", flush=True)
    for ln in summary:
        print("  ", ln, flush=True)
    for ln in panics:
        print("  PANIC:", ln, flush=True)
    return r.returncode, out

# Exact target substrings in shell.rs
CUTTER_TARGET = """            let inner = match mitres::cutter(mesh, t, &opened, stop) {"""
CUTTER_SKIP_LOFT = """            let is_new_loft = !supported && solid.any_node(|s| matches!(s, Solid::Loft { sections } if crate::sections::joined_anew(sections, stop)));
            let inner = match if is_new_loft { None } else { mitres::cutter(mesh, t, &opened, stop) } {"""

WH_TARGET = """        if !walls_hold(mesh, &result, t, open, stop)? { return Ok(Construction::Sampled); }"""
WH_DISABLED = """        if false { let _ = &result; return Ok(Construction::Sampled); }"""
WH_REFUSE = """        if !walls_hold(mesh, &result, t, open, stop)? { return Err(verify::failure()); }"""

SHEET_TARGET = """            if d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { return Ok(false); }"""
SHEET_DISABLED = """            if false && d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { return Ok(false); }"""

assert CUTTER_TARGET in ORIG
assert WH_TARGET in ORIG
assert SHEET_TARGET in ORIG

def apply_and_run(tag: str, edits):
    try:
        src = ORIG
        for old, new in edits:
            assert old in src, f"target not found for {tag}: {old[:60]}"
            src = src.replace(old, new, 1)
        SHELL_RS.write_text(src)
        return run_loft_shells(tag)
    finally:
        restore()

def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "all"
    if mode in ("baseline", "all"):
        restore()
        run_loft_shells("00_baseline_clean")
    if mode in ("pairs", "all"):
        _, out1 = apply_and_run("01_pair1_nocutter_nowallshold", [(CUTTER_TARGET, CUTTER_SKIP_LOFT), (WH_TARGET, WH_DISABLED)])
        failed1 = re.findall(r"test (\S+) \.\.\. FAILED", out1)
        for t in failed1:
            run_loft_shells(f"01b_restored_{t}", ["--", t, "--exact"])
        _, out2 = apply_and_run("02_pair2_nocutter_refuse_sampled", [(CUTTER_TARGET, CUTTER_SKIP_LOFT), (WH_TARGET, WH_REFUSE)])
        failed2 = re.findall(r"test (\S+) \.\.\. FAILED", out2)
        for t in failed2:
            run_loft_shells(f"02b_restored_{t}", ["--", t, "--exact"])
    if mode in ("singles", "all"):
        apply_and_run("03_single_nowallshold", [(WH_TARGET, WH_DISABLED)])
        apply_and_run("04_single_nosheet", [(SHEET_TARGET, SHEET_DISABLED)])
        apply_and_run("05_single_refuse_sampled", [(WH_TARGET, WH_REFUSE)])
        apply_and_run("06_single_nocutter_only", [(CUTTER_TARGET, CUTTER_SKIP_LOFT)])

if __name__ == "__main__":
    main()
