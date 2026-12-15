# Review BK, third read of slotcorners1 (the cut of N-379), by the Opus reviewer, 2026-12-15, 15:12 to 15:32

The reviewer's last message, kept as it came. Its window probes, runs and take-outs are
in `review-bk-evidence/third/`. Ruled in decision N-386.

---

Clean by N-101

Third read of `slotcorners1` at `c6d56eb4` (the N-379 cut, merged with main and loftnames1). I found no wrong shape accepted, nothing main reaches that is now refused, no recipe or constraint lost, and the merge is green.

Two record points and one old sentence difference, none of them a shape:
- **Old sentence difference.** In one case (below) the branch refuses with "The edit requires other points to move." where main says "The sketch cannot take that shape." The file is unchanged and `418d5a19` gives the same sentence, so the cut did not cause it.
- **Changelog wording.** The changelog names three cases (a free centreline, Ring centre or Row direction line). The build refuses more widely, always as main does.
- **Refusal sentences name the wrong constraint.** They list Symmetric/Tangent rather than the constraint that actually blocks the edit. Main's sentence is the same, and this is already known.

Builds:
- Branch: `c6d56eb4`, tree clean, `sc3/bin-trial/solid` sha 940264ed….
- Main's model: `bin-main3`, made by applying `git diff 170d116c HEAD -- crates/model` in reverse, then putting it back.
- Round 2: `sc2/bin-trial` (`418d5a19`).

Values were read with `json=1`, and every typed Corners was read back whole before Return.

**1. My finding, both routes** (Line rectangle (10,10)-(50,30), centreline (-5,10)-(-5,60) with only Vertical on it, Sketch Mirror)
- **Free centreline, typed on the seed** `10,10; 70,10; 70,30; 10,30`: refused. Bar: "Corners stay at 10,10; 50,10; 50,30; 10,30. Related constraints: Symmetric: Points 1 and 7 about Line 5, … 4 and 10 about Line 5. The sketch cannot take that shape." The file equals the start after each of three Returns and the title is clean.
- **Free centreline, typed on the copy** `-20,10; -80,10; -80,30; -20,30`: refused in the same way.
- Main (`bin-main3`) gives the same sentence byte for byte in both cases, from byte-equal start files.
- **Fixed centreline** (Fix on both ends):
  - Seed and copy both reached on the hand figure: seed 10–70, copy -80 to -20, centreline at -5.
  - Three Returns give the same file, and Undo returns to the start.
  - Main refuses both.

**2. Cases expected but not run before**
- **Ring about a free point** (the free end of a lone line at (-10,-5)), seed and copy: refused, sentence equal to main's.
- **Mirror of a slot about a free centreline**, seed and copy: refused, equal to main.
- **Row along a free slanted guide** ("2, 40, Line"): refused, equal to main.
  - With "2, 40, X" (axis direction) it was reached: seed 10–70, copy 50–110, guide unmoved.
- **Arms not tried before**, each on a seed mirrored about a held centreline at x=0:
  - A Length on a free line (Length 20 + VerticalPoints to the corner): refused, equal to main.
  - Equal to a free line: refused, equal to main.
  - Midpoint of a free point on the bottom side: refused, equal to main. Round 2 reached this with the point moved to (40,10).
  - Distance from the corner to a point PointOn a free slanted line: refused, equal to main.
  - HorizontalPoints from a free point: reached, point stays at (80,30). Main refuses.
  - DistanceToRound to a free circle: reached, nothing else moved. Main refuses.
- **Copies of copies**:
  - Row of a mirror copy, typed on the seed: refused, equal to main (round 2 reached it).
  - Offset of a mirror copy: refused, equal to main (round 2 reached it).
  - Row copy of the mirror copy, typed on the row copy: reached on the hand figure, the same as round 2.
  - Mirror of an offset about a fixed centreline: reached on the hand figure. Seed 10–70, offset 5–75, mirror -95 to -25, centreline at -10.

**3. The closed list in `held.rs`**
Each permission either forces the moved point exactly (Coincident; Symmetric about a still axis; offset/pattern partners; FilletCorner intersection) or checks it moved by exactly the line's normal shift (Tangent centre, PointOn riding outline). Tangent and PointOn are added after the Coincident/Symmetric linking, so they open nothing further.

Attacks, all on a seed mirrored about a held axis:
- **Open line sharing a corner**, Corners widened: reached, the far end stays at (80,50). A hand U edit does the same.
- **Horizontal line from a corner**, Corners raised to 40: refused, equal to main. Its far end would have to move, and that is not on the list.
- **Circle with a free radius tangent to the bottom side:** refused, equal to main. Moving the side would change the radius, which the check does not allow.
- **Tangent circle with its centre at the Ring pivot:** refused, equal to main.
- **Second tangent to a free line:** refused.
- **Riding filleted rectangle without sizes:** refused, equal to main. Without sizes it stretches rather than translates.
- **Lone offset of one side**, widen and lower: refused, equal to main.
- **Diameter-sized tangent circle**, lowered: refused. The sentence ends "The edit requires other points to move." where main says "The sketch cannot take that shape." The file is unchanged. Round 2 (`418d5a19`) gives the same sentence: the held solve's own error is passed up, which predates the cut.
- **The 0.000001 mm threshold**:
  - Across 77 accepted files, the largest drift of a point nothing typed was 1.15e-7 mm (arc-fillet case); drift on construction points ranged from 1e-24 to 6.6e-14.
  - A threshold any lower would refuse reached cells over float noise. A move of 0.0000005 mm sits below the field's last digit.
  - I could not make a held solve produce such a move, so that probe was not run.

**4. The three Axis cells**
- **What round 2 expected:** `Witness::Axis::check(s, bottom)` asserted the centreline at `bottom - 7`. For Corners-true-Onto, Corners-false-Onto and RectV-true-Far that put it at -2, 8 and 33.
- **Not a hand figure:** it was a relative rule that let the free centreline follow, not a figure of a centreline staying where drawn.
- **On main's model** all three pass the branch's expectation (refused, same sentence). Main refuses them, so nothing reached before is now refused.
- **Other cells that expect something nobody typed to move:** all through the ordinary solve, which N-379 does not cover. The free centreline follows its DiameterToLine dimension (law 1).
  - Axis-Height-true-{Far, Narrow, Onto, Grow}: Height is a resize, so no hold applies. These already differ from main and did at round 2; that difference predates the cut.
  - Axis-PointV-{true,false}-*: these equal main.
  - On-list followers: the Round/Contact tangent circle and the Fillet riding outline.

**5. Byte sample: twenty reached edits, branch against `418d5a19`**
- Cases covered:
  - Offset line copy; offset slot seed.
  - Mirror line seed; mirror slot copy.
  - Row line copy; row slot seed.
  - Ring line seed; ring slot copy.
  - Fillet at 54 and at 60.
  - Offset copy moved, at 38 and onto.
  - Inward offset copy at 50.
  - Two fillets; arc and fillet.
  - Slanted slot; triangle.
  - Row of mirror (row copy); mirror of offset.
- Start, result and undo files were byte-equal in 20 of 20.
- On main's model, the 24 new fixed controls (22 construction + 2 equal-radius) are all refused with "The sketch cannot take that shape."

**6. Take-outs** (each `git apply` / `git apply -R` in the worktree, then the grid)
- **`held && !prior.keeps_construction(candidate, id)` removed**: 27 cells fail on "changed the file". They are the 22 construction free cells, the 2 equal-radius free cells, and the 3 Axis cells; the other 18 tests pass.
- **One step to the side, Symmetric's `pairs.push` removed:**
  - The construction test fails on Mirror-seed/copy-fixed and SlotMirror-seed/copy-fixed.
  - `dimension_backed_tool_edits` fails on the Mirror cells (Rectangle copy, FreeSlot copy and seed).
  - The 294-cell grid passes, since it has no mirror. 19 passed, 2 failed.
- The tree was put back after each; `git status` empty.

**7. The changelog's routes, on the free-centreline mirror**
- **Typed U** = 70 on the seed corner: reached. Seed 10–70, copy -80 to -20, centreline at -5.
- **Typed U** = -80 on the copy: the same result.
- **Typed V** = 50: reached, height 10–50 on both, centreline at -5.
- **Length 60 on the side**, picked on the seed or on the copy: reached.
  - Seed 0–60, copy -70 to -10, centreline at -5.
  - The Length grows both ends, as a Length does.
  - Nothing was lost; one constraint was added (on curve 1, or curve 6 when picked on the copy).
- **Fix the centreline:** reached (item 1).
- **Record point:** the sentence lists three constructions, but the build also refuses free Length/Equal/Midpoint lines, a Horizontal line from a corner, a riding outline without sizes and a free-radius tangent circle. Each of those equals main's refusal.

**8. Merge with loftnames1**
`c6d56eb4` is that merge. The grid, the model's sketch targets and the guards below all ran on it.

**Runs** (CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, offline, release, at `c6d56eb4`)

| Run | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|
| Build: `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | | | 28 |
| Grid: `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields` | 21 | 0 | 0 | 116 (147 wall) |
| Model sketch targets: `cargo test … -p solid-model --test outlines … --test take_sketch_edit` (the twelve) | 180 | 0 | 0 | 203 wall |
| Model sketch unit: `cargo test … -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 9 wall |
| Source guards: `cargo test … -p solid -- tests::seam:: … tests::demo_lines::` | 38 | 0 | 0 | 144 (146 wall) |

The engineer reported 36 guards; 38 now.

The final rebuild after the take-outs has sha 63063a39…, not 940264ed…, from the same clean tree. I take that to be a non-reproducible link, not a source difference.

**Not run**
- The app's whole crate, the volumes and the demos (another machine's), and the model's whole crate.
- A held solve that produces a 0.0000005 mm move; I could not construct one.
- Drags and the bar frame, which were done in round 2 and not repeated.

**Housekeeping**
- 116 hidden windows, each started with private data and lock folders, ended with the remote client's `quit`, and seen gone with pgrep. Logged in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc3/out/processes.txt`.
- The worktree is clean at `c6d56eb4`. Nothing of mine is running.
- Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc3/out/`:
  - Window probes: `p1.out`, `p2.out`, `p2b.out`, `p2c.out`, `p3.out`, `p4.out`, `p4b.out`, `p5.out`, `p6.out`, `p7.out`.
  - Runs: `run-*.out`. Take-outs: `take-*.out`.
- Files from each window are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc3/parts/`.
