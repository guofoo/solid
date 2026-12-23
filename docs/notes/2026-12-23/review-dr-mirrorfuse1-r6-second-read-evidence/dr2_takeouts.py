#!/usr/bin/env python3
import os, subprocess, sys, time

W = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ"
R2 = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/r2"
SIB = os.path.join(W, "crates/engine/src/names/frames/extent/siblings.rs")

TAKEOUTS = [
    (
        "allowance_plate",
        "if section.outline.apart(&moved, 64. * f64::EPSILON * (1. + scale)) {",
        "if section.outline.apart(&moved, 1e-9 * (1. + (z1 - z0).abs() + lift.abs())) {",
        "apart::cylinders_a_hundred_millionth_apart_in_a_plate_take_a_radial_hole",
    ),
    (
        "allowance_law8",
        "if section.outline.apart(&moved, 64. * f64::EPSILON * (1. + scale)) {",
        "if section.outline.apart(&moved, 1e-9 * (1. + (z1 - z0).abs() + lift.abs())) {",
        "apart::cylinders_a_hundred_millionth_apart_keep_a_radial_hole_above_a_later_cut",
    ),
    (
        "unaccounted",
        "                    End::Unaccounted => return true,",
        "                    End::Unaccounted => {}",
        "class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words",
    ),
    (
        "given_back",
        "                    End::Copy => t[side] = seed_range[side],",
        "                    End::Copy => {}",
        "class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words",
    ),
    (
        "moved",
        "            if moved > tol {\n                return true;\n            }",
        "            let _ = moved;",
        "class::a_cut_and_a_copy_across_a_joined_cap_fail_in_mains_words",
    ),
    (
        "later_alone",
        "if self == End::Unaccounted && later_alone() {",
        "if false && self == End::Unaccounted && later_alone() {",
        "class::a_cut_of_the_whole_section_holds_the_end_under_a_turned_copy",
    ),
    (
        "tool",
        "one && self.tool_takes_beyond(first.unwrap_or(0), frame, &region, *axis, side, f[side], tol)",
        "one",
        "class::a_cut_and_a_copy_across_the_mirrored_end_fail_in_mains_words",
    ),
    (
        "joined_inside",
        "            return boundary.trims.iter().any(|(j, ps)| copy_face(*j) && inside(ps));",
        "            return false && boundary.trims.iter().any(|(j, ps)| copy_face(*j) && inside(ps));",
        "apart::a_flush_copy_takes_part_of_the_side_and_the_pick_fails_in_mains_words",
    ),
    (
        "whole",
        "        if self.seed_face_whole(i, seed, frame) {\n            return false;",
        "        if false && self.seed_face_whole(i, seed, frame) {\n            return false;",
        "class::a_whole_side_of_a_notched_octagon_keeps_its_centred_hole_on_both_copies",
    ),
]

env = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

def run_cmd(cmd):
    return subprocess.run(cmd, cwd=W, env=env, capture_output=True, text=True)

summary_lines = []
try:
    for name, old, new, flt in TAKEOUTS:
        with open(SIB) as f:
            src = f.read()
        assert src.count(old) == 1, f"{name}: pattern not unique ({src.count(old)})"
        with open(SIB, "w") as f:
            f.write(src.replace(old, new, 1))
        t0 = time.time()
        stamp = time.strftime("%a %b %d %H:%M:%S %Z %Y")
        p = run_cmd([
            "cargo", "test", "--release", "--offline",
            "-p", "solid-model", "--test", "copy_frames", flt, "--", "--exact",
        ])
        dt = time.time() - t0
        out = p.stdout + "\n" + p.stderr
        log_path = os.path.join(R2, f"takeout-{name}.log")
        with open(log_path, "w") as f:
            f.write(out)
        # Restore immediately
        r = run_cmd(["git", "checkout", "--", "crates/engine/src/names/frames/extent/siblings.rs"])
        assert r.returncode == 0, f"restore failed for {name}: {r.stderr}"
        assert run_cmd(["git", "diff", "--quiet"]).returncode == 0, f"dirty after {name}"
        panic_lines = []
        lines = out.splitlines()
        for idx, ln in enumerate(lines):
            if "panicked at" in ln:
                panic_lines.append(ln.strip())
                for k in range(1, 4):
                    if idx + k < len(lines) and lines[idx + k].strip() and not lines[idx + k].startswith("note:"):
                        panic_lines.append("  " + lines[idx + k].strip())
                break
        res_line = next((ln.strip() for ln in lines if ln.startswith("test result:")), "")
        entry = f"== {name} ({flt}) start={stamp} rc={p.returncode} secs={dt:.1f}\n  {res_line}"
        if panic_lines:
            entry += "\n  " + "\n  ".join(panic_lines)
        print(entry, flush=True)
        summary_lines.append(entry)

    # Restored full copy_frames run
    t0 = time.time()
    stamp = time.strftime("%a %b %d %H:%M:%S %Z %Y")
    p = run_cmd([
        "cargo", "test", "--release", "--offline",
        "-p", "solid-model", "--test", "copy_frames",
    ])
    dt = time.time() - t0
    out = p.stdout + "\n" + p.stderr
    with open(os.path.join(R2, "takeout-restored.log"), "w") as f:
        f.write(out)
    res_line = next((ln.strip() for ln in out.splitlines() if ln.startswith("test result:")), "")
    entry = f"== restored (copy_frames) start={stamp} rc={p.returncode} secs={dt:.1f}\n  {res_line}"
    print(entry, flush=True)
    summary_lines.append(entry)
finally:
    run_cmd(["git", "checkout", "--", "crates/engine/src/names/frames/extent/siblings.rs"])

with open(os.path.join(R2, "takeouts-summary.txt"), "w") as f:
    f.write("\n".join(summary_lines) + "\n")
