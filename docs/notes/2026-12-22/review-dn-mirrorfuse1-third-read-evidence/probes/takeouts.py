#!/usr/bin/env python3
"""Take each piece out alone in the trial worktree, run the named test, restore, run again."""
import os, subprocess, sys, time
from pathlib import Path

W = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ")
LOG = Path("/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dn/logs")
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")
MODEL = ["cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "copy_frames", "--"]
ENGINE = ["cargo", "test", "--release", "--offline", "-p", "solid-engine", "--lib", "--"]

T = [
    ("flat_clipping", "crates/engine/src/names/frames/extent.rs",
     """            let [a, b] = patch
                .area(&masks)
                .range(&cell, [[1., 0.], [0., 1.]][j], |p| p[j])?;
            (b > a).then_some((a + b) / 2.)""",
     """            let _ = (&patch, &masks, &cell);
            Some((lo[j] + hi[j]) / 2.)""",
     MODEL + ["trimmed::only_the_exposed_boss_top_centres_the_hole"]),
    ("axial_clipping", "crates/engine/src/radial_hole.rs",
     "let limits = [a.max(lo), b.min(hi)];", "let limits = { let _ = (lo, hi); [a, b] };",
     MODEL + ["trimmed::visible_ends_of_joined_cylinders"]),
    ("crossing_check", "crates/engine/src/names/frames/extent/siblings.rs",
     "pub(crate) fn sibling_obstructs(&self, i: usize, name: &PickName) -> bool {",
     "pub(crate) fn sibling_obstructs(&self, i: usize, name: &PickName) -> bool {\n        if true { return false; }",
     MODEL + ["trimmed::a_crossing_copy_cannot_recentre_a_hole"]),
    ("radial_limits", "crates/engine/src/radial_hole.rs",
     "        if joined {\n            // Reorient first.", "        if false && joined {\n            // Reorient first.",
     MODEL + ["extents::axial_limits_belong_to_one_cylinder"]),
    ("flat_centre", "crates/engine/src/bindings.rs",
     "Some(n) if self.joined_instance(i, n) => self.seed_centre(i, n)?,",
     "Some(n) if false && self.joined_instance(i, n) => self.seed_centre(i, n)?,",
     MODEL + ["extents::centre_"]),
    ("edge_refusal", "crates/engine/src/bindings.rs",
     "if mesh.joined_face(n).is_some() {", "if false && mesh.joined_face(n).is_some() {",
     MODEL + ["extents::losing_the_two_named_edges"]),
    ("joined_lookup", "crates/engine/src/exact/names.rs",
     "                        reduced.insert(f.clone(), base.clone());\n", "",
     MODEL + ["joined::keep_joins"]),
    ("removed_label", "crates/model/src/document.rs",
     "self.repeat_name(repeat).or_else(|| {", "self.repeat_name(repeat).or_else(|| { if true { return None; }",
     MODEL + ["joined::deleting_a_marked_repeat"]),
    ("sketchholes_descent", "crates/engine/src/names/frames.rs",
     "Self::SketchHoles(holes) => todo.push((&holes.stock, path, None)),", "Self::SketchHoles(_) => {}",
     ENGINE + ["names::frames::copy_path_before_sketch_holes"]),
]

def run(cmd, log):
    t0 = time.time()
    d = subprocess.run(["date"], capture_output=True, text=True).stdout.strip()
    with open(log, "w") as f:
        f.write(f"start {d}\n")
        f.flush()
        r = subprocess.run(cmd, cwd=W, env=ENV, stdout=f, stderr=subprocess.STDOUT)
        d2 = subprocess.run(["date"], capture_output=True, text=True).stdout.strip()
        f.write(f"\nexit {r.returncode} secs {time.time()-t0:.0f} end {d2}\n")
    return r.returncode

def summary(log):
    lines = Path(log).read_text().splitlines()
    res = [l for l in lines if l.startswith("test result")]
    pan = [l for l in lines if "panicked at" in l]
    idx = [i for i, l in enumerate(lines) if "panicked at" in l]
    detail = [lines[i + 1][:300] for i in idx if i + 1 < len(lines)]
    return res, pan, detail

only = sys.argv[1:]
for name, path, old, new, cmd in T:
    if only and name not in only:
        continue
    p = W / path
    text = p.read_text()
    assert text.count(old) == 1, (name, text.count(old))
    st = subprocess.run(["git", "status", "--short"], cwd=W, capture_output=True, text=True).stdout
    assert st.strip() == "?? crates/model/examples/dnprobe.rs", st
    p.write_text(text.replace(old, new))
    try:
        code = run(cmd, LOG / f"take-{name}-out.log")
    finally:
        p.write_text(text)
    assert subprocess.run(["git", "diff", "--quiet"], cwd=W).returncode == 0
    code2 = run(cmd, LOG / f"take-{name}-back.log")
    r1, p1, d1 = summary(LOG / f"take-{name}-out.log")
    r2, _, _ = summary(LOG / f"take-{name}-back.log")
    print(f"== {name}: out exit {code} {r1} | back exit {code2} {r2}")
    for a, b in zip(p1, d1):
        print("   ", a.strip()[:200], "::", b.strip())
    sys.stdout.flush()
