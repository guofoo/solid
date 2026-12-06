Not clean: two things hold the merge, at 5d48141f and unchanged at the follow-up's head 8899bf6a. (1) An old file (version < 8) whose sketch meets its tolerance opens marked changed, with a false sentence saying it was "adjusted". (2) The channel's 12- refusal now names Length 7, which plays no part in the conflict. Ruling 2 also fails no test when it is taken out.

Reviewer Z, read-only, of `exact2` at 5d48141f, plus a delta read to 8899bf6a. Times are from `date`, Sat 2026-12-05 PST. Runs went from about 16:30 to 20:05.
Scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ.
- `head/` is a `git archive` of 5d48141f with its own target, `target-head`.
- `main/` is a `git archive` of b9f1f85e with its own target, `target-main`.
- `old/` is a `git archive` of 93abbb51.

The worktree .worktrees/reviewB is at 5d48141f and has no changes. The private copy was put back after every variant.

## Findings, worst first

1. **Opening a legacy file marks it changed and says it was adjusted when it was not.**
   - Kind: no-change rule (ruling 4) and a sentence that became false. CONFIRMED.
   - What happens:
     - I made a version-7 file whose sketch has a coincident pair stored 1e-9 mm apart: `legacy7.solid`, made by rz_legacy.rs.
     - On the branch, the window opens it as "legacy7.solid *" and says "Opened legacy7.solid. Profile was adjusted to meet its dimensions. It moved by at most 0.000001 mm".
     - `main` opens the same file clean, with no sentence.
   - Cause: in `crates/model/src/file/sketch.rs`, `solve_stored`'s legacy branch (version < 8, `solve_legacy_angles`) never sets `repaired` to false. So any movement above 0, even the floor's own tidying, gives the note and a modified document.
   - Version 9 and 10 files behave correctly (step 2).
   - It is narrow: no tracked file has a version < 8 sketch. It still breaks ruling 4 ("opening does not mark the document changed") and adds a false sentence.
   - HOLDS by the brief's letter. This branch only. Unchanged at 8899bf6a: the branch's own source changes against main are identical line for line at both heads.

2. **The channel's 12- refusal names a relation outside the conflict.**
   - Kind: a sentence that became false. CONFIRMED.
   - File: `crates/model/tests/fixtures/fully-fixed-edits.tsv`, 3 rows (row 1, 12-). The rows are the same at 8899bf6a.
   - The sentence: "Refused: the constraints cannot all hold. Conflicts with Angle 1 = 0°, Angle 5 = 162°, Length 7 = 3 mm, Parallel: Line 5, Line 1."
   - Length 7 takes no part in the conflict. Angle 1 + Angle 5 + Parallel is the whole minimal conflict, and `main`'s sentence was exactly that.
   - Cause: `main`'s. The failing list is whatever rows are left unsatisfied at a least-squares compromise, so it depends on the seed, and the branch's seed differs.
   - HOLDS by the letter ("no sentence that became false"). The cause is `main`'s; this branch exposes it.

3. **Ruling 2 fails no test when taken out.**
   - Kind: test gap. CONFIRMED.
   - Taken out: a class holding two fixed points is not made one.
   - Result: engine 443/0, and model 672/0 on the 60-binary set below, which includes one_pose and one_pose_lever.
   - My step-4 probe shows what ruling 2 does: a reference point 9e-7 mm from a Fix takes the winner's numbers on the branch.
   - Small by the brief's merge list (no wrong number). By N-103 the ruling is not "done" without a failing test. Branch only.

4. **one_pose's corpus test does not hold ruling 1** (with ruling 1 out, it still passes). Ruling 1 is held only by sketch_tools' tangent-equal-circle test and by the engine's held-arc unit test. Small (test thinness). CONFIRMED.

5. **The saved lever still stores Sketch 3 at x=80 while it builds at 100.** This is `main`'s stale-reference fault and the volume is right. Small; `main` has it.

## Old files against the branch (steps 1–2)

Corpus: 676 tracked .solid files at 93abbb51, opened and saved on both builds with my rz_probe.

- **Text and lists**
  - The text with numbers removed is identical in 676/676, and no integer changed.
  - The per-sketch lists (freedom, free points and radii, redundant, failing) and is_modified are identical, as are the open notes (2440 lines).
- **Numbers that moved**
  - 126 files moved numbers, 2036 numbers in all.
  - The largest move is 1.98e-7 mm (pillow-h60-approx, 11.999999801604138 to 11.999999999999996). None moved by 1e-6 or more.
- **Second save and reverse direction**
  - A second save is the same bytes in 676/676.
  - `main` opens every branch save with the same lists and saves it to the same bytes (676/676).
- **In the window (lever-changed)**
  - Open and quit: the file is untouched and the title clean.
  - Open and Save gives the probe's bytes.
  - Box, then Undo: the title is clean.
  - Crash and reopen: no recovery offered, and the file is untouched.
  - lever-trim-refused saves 4 numbers that differ, at most 2.2e-12.
- Legacy v7: finding 1.

## Steps 3–6

- **Two systems (3a–3g):** the lists and words are identical to `main`'s. The cases cover redundant, failing, refused and a non-finite diameter. A refusal leaves the pose as it was.
- **Two fixed things at one place**
  - At 9e-7 and 1e-10 mm, both builds accept; on the branch the points become one at the winner.
  - At 1.1e-6 mm, both builds refuse with the same lists.
- **Free points:** of 203, 199 are bit-identical and 4 moved, by at most 5.9e-8. No free radius moved.
- **Two-solution cases:** the branch keeps the same solution, moving about 1e-9.
- **CPU** (channel sketch 3, 291 rows, 40 edits of dimension 8, `/usr/bin/time` user time)
  - Branch 90.34 s against `main`'s 86.38 s (+4.6%).
  - Settle there ends NotConverged, so the first pose is kept.
- **Drags D1–D5 (model level)**
  - The dragged point lands exactly on the target.
  - In D2, the branch is exact where `main` leaves 2.7e-12.
  - Resave is the same bytes on both builds.

## The four changed sentences

- **Channel 12+:** the new sentence is true and is the unique minimal conflict. The old one named Angles 2, 6 and 8 falsely.
- **Channel 12- (3 files):** FALSE; it adds Length 7 (finding 2).
- **Tangent equal circle:** "The hole only touches the plate's edge" is true. The old "outlines overlap" came from rounding.
- **sketch_miss:** the block opens solved, as ruling 4 intends. True.

## The lever (step 8)

- **In the window**, U's case (Radius 17.125, Diameter 34.25):
  - The branch builds the small boss, and Cut 1 = 29786.568, U's hand figure.
  - Only Fillet 1 asks for a re-pick of the edge.
  - `main` drops Sketch 3 and Hole 2 (29472.409).
- **My table** (rz_lever: r = 15, 16.5, 17.03, 17.125, 18 × fillet R1–R4, 20 cells, model level)
  - Each Fillet 1 volume is compared with Cut 1 plus my hand fill formula.
  - The branch builds all 20, with the worst gap 6.8e-4 mm3 (17.125 R4). All 20 are within 0.001.
  - `main` loses Sketch 3 ("Extrude 1 edge (Arc 2 / top) is gone") at 17.03 and 17.125, in 8 of 20 cells.
  - At 16.5 R4, the branch is 6.3e-4 from hand and `main` 3.2e-3.

## Volumes table (step 9; 7 changed lines)

| Part | Old | New | Hand figure | Verdict |
| --- | --- | --- | --- | --- |
| knob, knob-revolve-approx | .710219 | .710214 | about .710214 (with the stored Length 19.99999999799998) | new matches |
| flange | 255840.376008 | .376074 | 255840.3760747 | new matches; old was 6.7e-5 off |
| cap | | moved 6e-6 | not worked (cross hole) | not checked |
| pillow, pillow-160-approx | | edges 76 to 74 | | Chamfer 1 finds both bore rims on both builds (pictures in gui/) |
| pillow-h60-approx | | volume moved 6.3e-5 | not worked | not checked |

For the pillow lines, I did not produce the edge lists, so the 76 to 74 change is unexplained.

## Each ruling taken out, alone (step 10)

Each ruling was taken out in the private copy. Every run used the full engine suite. The model suite was run on a subset:
- R1–R3 used 60 test binaries plus `--lib`, with delete_table, sketch_anchors, hole_copies, exact_* and the other long ones left out (`tools/sets.sh` SETA).
- R4 and R5 used the 12 file and pick binaries plus `--lib` (SETB), and R5 added one_pose_lever.

| Ruling | Tests that failed |
| --- | --- |
| 1 (no merge of free classes, shared radius or typed radius) | 2: engine `a_held_arc_is_refreshed_whole_or_not_at_all`; model `making_one_equal_circle_tangent_keeps_both_radii_...` |
| 2 (two fixed points not made one) | **0** (finding 3) |
| 3 (no floor) | 2: one_pose `what_the_relations_make_one_is_stored_as_one_...`; sketch_miss `a_stored_sketch_off_its_dimensions_...` |
| 4's flag (old text kept after a settle) | 1: sketch_miss, the same test |
| 5 (held curve refreshed point by point) | 1: engine `a_held_arc_is_refreshed_whole_or_not_at_all`; the lever table still passed |

## The runs (step 11, at 5d48141f, my private copy)

| Run | Result | Time |
| --- | --- | --- |
| model (SOLID_SKETCH_COMPARE=1) | 720 passed, 0 failed, 4 ignored | 17:30–18:01 |
| engine | 443 passed, 0 failed | to 18:07 |
| app | 903 passed, 0 failed, 4 ignored | to 18:17 |
| volumes | 39 compared, all as recorded | to 18:20 |
| demos | 34 passed, 0 did not | to 18:41 |

## The follow-up (to 8899bf6a)

Read as the coordinator asked: only as far as it changes the not-clean verdict above.

- The branch's own source changes against `main` (`git diff f8f9954b 8899bf6a` against `git diff 9745a4e0 5d48141f`, over `crates/*/src`, `app/src` and `vendor`) are identical line for line. So findings 1, 3 and 4 stand as they are.
- `fully-fixed-edits.tsv` at 8899bf6a still holds the three 12- rows with Length 7, so finding 2 stands.
- The delta changes only tests, fixtures, gate parts, volumes.txt, demos and notes.
- Delta item 6, the lever at 0.001: my 20-cell table above (at 5d48141f, which has no fillet2 merged) is within 6.8e-4. I did not run the engineer's eleven cells.

## Probes not run, and why

- **Delta items not run**, because the coordinator's instruction was to do the delta only as far as it changes a not-clean verdict:
  - 1: old_files.txt remade with the frozen `main`, and with rulings 3 and 4 out.
  - 2: the 16 files with a 1.4e-6 pick, opened by a8acf10d and b9f1f85e. This is the one that could hold on its own and should be run before the merge.
  - 3: the loosened masked comparisons.
  - 4: the 21 first-pose sketches.
  - 5: the app test 30 times.
- **Window drags (step 6):** time. The model-level drags stand in for them.
- **Hand figures for cap and pillow-h60, and the pillow edge lists (76 to 74):** time.
- **rz_edges on U's five hair files:** time. They Fix the boss off-centre with no coincident ties, so I expect them not to change, but I did not check.
- **The full model suite under each variant:** each run takes about 31 minutes, so I used the subsets above.

Apps I started: all quit and confirmed gone with pgrep. The running `solid` processes belong to reviewR, not to me.
