## Part 1 — mirrorfuse1

Sat Dec 19 20:17:14 to 20:28:59 PST 2026, from `date`. Review head **`81a1dbb8`** changes tests only.

The two-point document produces `Solid::SketchHoles` at `crates/model/src/document/sketch_holes.rs:155–173`. The worker replaces it at `crates/engine/src/bindings.rs:747–760`, so checking the final mesh exercises `Holes`. The model test now checks the recipe before building and measures the result after moving the Mirror. The new engine test asks that unresolved recipe for its path directly.

With only the descent removed, `copy_path_before_sketch_holes_resolve_their_entries` panicked at `crates/engine/src/names/frames.rs:333:5` with “SketchHoles lost the stock's repeat path”, left `[]`, right `[2]`.

| Release offline, four threads | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Private take-out | 101 | 0 | 1 | 0 | 14 |
| Model row | 0 | 1 | 0 | 0 | 8 |
| Engine | 0 | 482 | 0 | 0 | 464 |
| Model copy_frames | 0 | 15 | 0 | 0 | 29 |
| Seven app guards | 0 | 43 | 0 | 0 | 141 |

## Part 2 — stopped at gate 1

**The unique-copy capture changes 1,058 true failure sentences.** I created `fuseplace1` at `81a1dbb8` and stopped before changing source or committing on it. Started Sat Dec 19 20:29:17 PST 2026.

`r7/gates.py` exited 1. It compared the round 1 model builds in `r6/head.log` and `r6/click.log` against both stage 2 tables. Those builds already exercised (m1) privately, including reopening the marked documents. Part 1 changed only tests. My round 1 counts compared failure categories and missed changes within “true”.

| Gate 1 | States | Same body and words | Changed words |
|---|---:|---:|---:|
| Right | 18,030 | 18,030 | 0 |
| True failure | 9,520 | 8,462 | 1,058 |

All recorded geometry fields matched at the tables’ precision. Every difference was a unique hit that acquired the intended copy mark. None would take the ambiguous-pick path through (m2) or (m3). `r7/gate1_changes.tsv` lists all 1,058 states, including the dependent rows’ sentences. They represent 330 distinct edits. Count changes account for 582 states, suppression for 272 and deletion for 204. Hole accounts for 602, and Sketch, Plane, Extrude and Cut for 114 each.

**One replay.** Mirror the boss across its side at x = −15 mm with Keep original on. Pick (−10, −15, 20) on the fused top for a diameter-2 mm, depth-2 mm Hole. Only the copy covers that point. Delete the Mirror alone. Both builds leave 101,000 mm³ and the Hole fails.

- Before — “The hole entry is outside its named face.”
- With (m1) — “Hole 1: the end of Extrude 2, a copy of Mirror 1 (removed) is gone. The saved pick needs a replacement.”

At 45° about the origin axis, reducing three positions to two after picking the last copy changes “Sketch 4: the end of Extrude 3 is gone. Pick a flat face.” to “Sketch 4: the end of Extrude 3, copy 3 of Circular Pattern 1 is gone. Pick a flat face.”

The common name can still resolve on the original after deletion. A marked name requires its slot. `crates/model/src/document.rs:738–740,780–787` rebuilds the words from that name and the retained repeat label. **I recommend allowing the listed wording changes for newly marked picks while keeping exact sentence equality for older files.** That preserves the removed-repeat wording required by N-554.

**Gates 2 and 3 were not run against a new build.** The script inventoried 1,345 tracked parts and three demo fixtures. It recounted the combined targets only — 654 wrong and 696 untrue to right, 3,520 wrong to true failure, 1,800 wrong and 540 untrue unchanged. No new format, version refusal, (m3) sentence, take-outs, Part 2 suites or volume gate were reached. No windows or demos ran.

`git log --oneline mirrorfuse1..HEAD` and `git status --short` were empty.
Finished Sat Dec 19 20:30:42 PST 2026, from `date`.
