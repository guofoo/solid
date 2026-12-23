#!/usr/bin/env python3
"""Review DR Item 5: run every take-out from round 5 report section 5, each alone,
confirm red with panic line, restore, confirm green."""
import os, re, subprocess, time
from pathlib import Path

ROOT = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ")
OUT = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/takeouts")
OUT.mkdir(parents=True, exist_ok=True)
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

EDITS = {
    "arc_union": [(
        "crates/engine/src/names/frames/extent/siblings.rs",
        "                Relation::Arc(arc) if normal.is_none() => arcs.push(arc),",
        "                Relation::Arc(_) if normal.is_none() => crossed = true,",
    )],
    "outlines_apart": [(
        "crates/engine/src/names/frames/extent/siblings.rs",
        "    if section.outline.apart(&moved, tol) {",
        "    if false && section.outline.apart(&moved, tol) {",
    )],
    "full_height": [(
        "crates/engine/src/names/frames/extent/siblings.rs",
        "                    full_height &= tall;",
        "                    full_height &= tall && false;",
    )],
    "measure_kept": [(
        "crates/engine/src/names/frames/extent/siblings.rs",
        "&& !self.measure_kept(i, name, tol, full_height)",
        "&& !(false && self.measure_kept(i, name, tol, full_height))",
    )],
    "flat_side": [(
        "crates/engine/src/names/frames/extent.rs",
        "                seed.flat_side((axes, origin), n, sub(boundary.centroid, origin))?",
        "                { let _ = seed.flat_side((axes, origin), n, sub(boundary.centroid, origin)); return None }",
    )],
    "clearance": [(
        "crates/engine/src/sketch/apart.rs",
        "|| clearance(e, f) <= gap",
        "|| clearance(e, f) < -gap",
    )],
    "whole_first_alone": [(
        "crates/engine/src/names/frames/extent/siblings.rs",
        "        if self.seed_face_whole(i, seed, frame) {\n            return false;\n        }",
        "        if false && self.seed_face_whole(i, seed, frame) {\n            return false;\n        }",
    )],
    "whole_apart_kept_triple": [
        (
            "crates/engine/src/names/frames/extent/siblings.rs",
            "        if self.seed_face_whole(i, seed, frame) {\n            return false;\n        }",
            "        if false && self.seed_face_whole(i, seed, frame) {\n            return false;\n        }",
        ),
        (
            "crates/engine/src/names/frames/extent/siblings.rs",
            "    if section.outline.apart(&moved, tol) {",
            "    if false && section.outline.apart(&moved, tol) {",
        ),
        (
            "crates/engine/src/names/frames/extent/siblings.rs",
            "&& !self.measure_kept(i, name, tol, full_height)",
            "&& !(false && self.measure_kept(i, name, tol, full_height))",
        ),
    ],
}

def now():
    return subprocess.check_output(["date"], text=True).strip()

def run_test(log_name):
    t0 = time.monotonic()
    start = now()
    p = subprocess.run(
        ["cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "copy_frames", "apart::"],
        cwd=ROOT, env=ENV, text=True, capture_output=True,
    )
    dt = time.monotonic() - t0
    txt = p.stdout + "\n" + p.stderr
    (OUT / f"{log_name}.log").write_text(txt)
    m = re.search(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", txt)
    res = f"{m.group(1)} ({m.group(2)} passed, {m.group(3)} failed, {m.group(4)} ignored)" if m else "no summary"
    panics = []
    lines = txt.splitlines()
    for i, line in enumerate(lines):
        if "panicked at " in line:
            msg = lines[i + 1].strip() if i + 1 < len(lines) else ""
            panics.append(f"{line.strip()} | {msg}")
    return start, p.returncode, res, dt, panics

def restore():
    subprocess.run(["git", "checkout", "--", "crates/engine/src/"], cwd=ROOT, check=True)
    # Remove any untracked files under crates/engine/src if created? No, revert restores tracked files.
    st = subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True).strip()
    assert st == "", f"dirty after restore: {st}"

# 0. Whole repair taken out (engine files from 65ad912e = d418600c~4)
print("=== whole_repair ===")
try:
    # Check out engine files from 65ad912e (parent of round 5) — exact.rs untouched by round 5!
    files = subprocess.check_output(
        ["git", "diff", "--name-only", "65ad912e..d418600c", "--", "crates/engine/src/"],
        cwd=ROOT, text=True,
    ).splitlines()
    for f in files:
        r = subprocess.run(["git", "cat-file", "-e", f"65ad912e:{f}"], cwd=ROOT)
        if r.returncode == 0:
            subprocess.run(["git", "checkout", "65ad912e", "--", f], cwd=ROOT, check=True)
        else:
            (ROOT / f).unlink()
    start, rc, res, dt, panics = run_test("whole_repair_out")
    print(f"OUT  whole_repair: start={start} rc={rc} {res} {dt:.1f}s")
    for pl in panics[:3]:
        print(f"  PANIC: {pl}")
finally:
    subprocess.run(["git", "checkout", "HEAD", "--", "crates/engine/src/"], cwd=ROOT, check=True)
    st = subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True).strip()
    assert st == "", f"dirty after whole_repair restore: {st}"

start, rc, res, dt, _ = run_test("whole_repair_restored")
print(f"BACK whole_repair: start={start} rc={rc} {res} {dt:.1f}s")

for name, patches in EDITS.items():
    print(f"=== {name} ===")
    try:
        for rel, old, new in patches:
            p = ROOT / rel
            s = p.read_text()
            assert s.count(old) == 1, f"{name}: pattern not unique in {rel}"
            p.write_text(s.replace(old, new, 1))
        start, rc, res, dt, panics = run_test(f"{name}_out")
        print(f"OUT  {name}: start={start} rc={rc} {res} {dt:.1f}s")
        for pl in panics[:2]:
            print(f"  PANIC: {pl}")
    finally:
        restore()

start, rc, res, dt, _ = run_test("final_restored")
print(f"BACK final_restored: start={start} rc={rc} {res} {dt:.1f}s")
