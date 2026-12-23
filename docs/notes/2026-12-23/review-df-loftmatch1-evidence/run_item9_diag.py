import os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewP")
DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df")
SHELL_RS = ROOT / "crates/engine/src/shell.rs"
ORIG = SHELL_RS.read_text()
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

def restore():
    subprocess.run(["git", "checkout", "--", "crates/engine/src/shell.rs"], cwd=ROOT, check=True)
    probe_dst = ROOT / "crates/model/tests/df_probe_9.rs"
    if probe_dst.exists():
        probe_dst.unlink()

# Add lightweight diagnostic prints inside `stacked` and `walls_hold` (no logic changed!)
EDITS = [
    (
        """    let (area, size) = (total_area(&result), result.bounding_box().size().length());
    let right = cavity > 0. && expected > 0. && closed(&result)
        && (volume(&result, origin) - expected).abs() <= crate::digits::FACET_ROUNDING * area * size;
    Ok(right.then_some(node))""",
        """    let (area, size) = (total_area(&result), result.bounding_box().size().length());
    let diff = (volume(&result, origin) - expected).abs();
    let bound = crate::digits::FACET_ROUNDING * area * size;
    let is_closed = closed(&result);
    eprintln!("DF9_STACK closed={} cavity={:.3e} expected={:.3e} diff={:.3e} bound={:.3e} ratio={:.6}", is_closed, cavity, expected, diff, bound, if bound > 0. { diff / bound } else { -1. });
    let right = cavity > 0. && expected > 0. && is_closed && diff <= bound;
    Ok(right.then_some(node))""",
    ),
    (
        """    if (on - whole).abs() > 1e-7 * whole { return Ok(false); }""",
        """    if (on - whole).abs() > 1e-7 * whole { eprintln!("DF9_WH FAIL_AREA on={:.6} whole={:.6} rel={:.3e}", on, whole, (on - whole).abs() / whole); return Ok(false); }""",
    ),
    (
        """            if d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { return Ok(false); }""",
        """            if d < t / 2. && stock.triangle_normal(k as usize).dot(n) < -(1. - 1e-6) { eprintln!("DF9_WH FAIL_SHEET d={:.3e} t={:.3e}", d, t); return Ok(false); }""",
    ),
    (
        """                    if !strip && dst.inside(p) { return Ok(false); }""",
        """                    if !strip && dst.inside(p) { eprintln!("DF9_WH FAIL_INTERIOR depth={}", depth); return Ok(false); }""",
    ),
    (
        """    Ok(true)
}

// A rectangular prism""",
        """    eprintln!("DF9_WH PASS");
    Ok(true)
}

// A rectangular prism""",
    ),
]

def main():
    try:
        src = ORIG
        for old, new in EDITS:
            assert old in src, f"missing target: {old[:60]}"
            src = src.replace(old, new, 1)
        SHELL_RS.write_text(src)
        (ROOT / "crates/model/tests/df_probe_9.rs").write_text((DIR / "probe_9_arm_and_stack.rs").read_text())
        ts = subprocess.run(["date"], text=True, capture_output=True).stdout.strip()
        t0 = time.monotonic()
        r = subprocess.run(
            ["cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "df_probe_9", "--", "df_item9_probe_arm_checks_and_stack_bound", "--exact", "--nocapture"],
            cwd=ROOT, env=ENV, text=True, capture_output=True
        )
        dt = time.monotonic() - t0
        (DIR / "item9_diag.log").write_text(r.stdout + "\n--- STDERR ---\n" + r.stderr)
        print(f"=== item9_diag | start={ts} | exit={r.returncode} | wall={dt:.2f}s ===")
        for ln in (r.stdout + "\n" + r.stderr).splitlines():
            if ln.startswith(("DF9_", "test result:")):
                print(ln)
    finally:
        restore()

if __name__ == "__main__":
    main()
