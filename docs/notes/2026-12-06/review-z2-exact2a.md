Not clean: the channel's 12- refusal still names "Length 7 = 3 mm", which plays no part in the conflict. That is a sentence that became false, and the test passes because this branch rewrote its expectation to that sentence. The hand-back's "fully-fixed-edits.tsv is main's" is also untrue.

Reviewer Z, second part, read-only, of `exact2a` at 798c311f. Times are from `date`, Sun 2026-12-06 PST, 04:09 to 05:05.
- Worktree .worktrees/reviewB is at 798c311f, rebuilt at 04:10 (0 changes, nothing edited).
- Private copies:
  - `reviewZ/h2` is a `git archive` of 798c311f with its own target, `target-h2`.
  - `reviewZ/m2` is a `git archive` of bc746045 with its own target, `target-m2`.
  - Both carry my solver counters (`tools/instrument.py`). Each was put back after every fault, and `git status` is clean apart from my rz_* tests.
- Logs are in `reviewZ/z2/`; each starts with the binary and commit.

## Findings, worst first

1. **The 12- refusal names a relation outside the conflict.**
   - Kind: a sentence that became false. CONFIRMED, as finding 2 of the first part.
   - File: `crates/model/tests/fixtures/fully-fixed-edits.tsv`, 3 rows (row 1, 12-).
   - At 798c311f the expected sentence is still "...Conflicts with Angle 1 = 0°, Angle 5 = 162°, Length 7 = 3 mm, Parallel: Line 5, Line 1."
   - Length 7 is not in the conflict. `main`'s row reads "...Angle 1 = 0°, Angle 5 = 162°, Parallel: Line 5, Line 1."
   - `git diff bc746045 798c311f -- fully-fixed-edits.tsv` shows 6 changed rows: 12+ and 12- in each of 3 files. So the file is not `main`'s, as the hand-back says.
   - The test passes because this branch wrote the false sentence in as the expectation.
   - The cause is `main`'s: the failing list depends on the seed of a least-squares stop. The filter that would answer it is held back (N-126).
   - HOLDS by the letter ("no sentence that became false"). `main`'s build says the true sentence.

2. **An edit's solver work on the UI thread.**
   - Kind: cost, counted (N-078). CONFIRMED.
   - Counted as platform `System::solve` calls, their iterations, and row evaluations (iterations × rows); table below.
   - On the channel's 291-relation sketch, one drag tick:
     - `main`: 1 call, 1 iteration.
     - This head: 11–17 calls, 8–41 iterations, 2 settles. That is ×16 to ×47 in row evaluations.
   - On a Trim cell (`four-trim-main.solid`, 18 relations, where settle does not reach the floor):
     - A drag tick goes from 0 to 200 iterations (×190–198). Both settles run to the 100-iteration cap and their pose is thrown away.
     - A Trim goes from 0 to 103 iterations (×103), and a refused relation ×34.
   - Most of this is the settle stage (N-119), present since 5d48141f; I did not count tick costs in the first part.
   - 798c311f's own share: on `bushing.solid` a drag tick goes from 2 to 4 settles (×2 to ×3 in row evaluations against `main`).
   - Typed sizes: ×1.1 to ×1.7.
   - By the brief, a cost that doubles on the UI thread is a finding. It does not hold by the clean definition (no wrong number). Architect's call: F3 (send to the worker), or skip settle on drag ticks.

3. **The loosened opens-as-main rule covers 288 files, not 12.**
   - Kind: test loosened wider than said. CONFIRMED.
   - `old_files/mod.rs` makes every file under `crates/model/tests/fixtures/opens-as-main/` an "old file", held only within 1e-6.
   - The head still saves 276 of the 288 to their own bytes. The 12 that differ move by at most 9.04e-10 (below).
   - So 276 cells lost their byte check for no reason. Small (test thinness). This branch only.

4. **The link's R2 fillet: the engine is 1.1e-3 mm3 below my hand figure.**
   - Kind: number at the 1e-3 level. SUSPECTED.
   - My figure is 58287.472096 (formula below); the engine's is 58287.470977.
   - The difference is just over the 0.001 the lever is held to. It is either the shape of the fillet's ends at the tangent junction or the kernel's integration.
   - Small. The designer's 58287.464 is the hand figure rounded too soon (her R3 is 0.016 low on the same formula). Not 0.007 wrong.

## The five findings of the first part, replayed

| # | Result |
| --- | --- |
| 1 | FIXED. Three version-7 files (a coincident pair 1e-9 apart, an angle 1e-9 off, a typed length 1e-9 off) open in the hidden window on this head clean: no "*", status "Opened X.solid", no sentence, file untouched. Same on frozen `main` (`z2/legacy/window.log`). |
| 2 | NOT FIXED (finding 1 above). |
| 3 | FIXED: with ruling 2 taken out, 5 tests fail (list below). |
| 4 | FIXED: with ruling 1 taken out, the corpus test fails with "coincident: 7 of 85 stored as two numbers". It counts by kind, before (`BEFORE`) and after (`LEFT`), as it says. |
| 5 | Saved lever stores Sketch 3 at x=80 (`main`'s stale reference): not re-run. |

Tests that fail with each ruling taken out (engine in full, plus 11 model binaries):

| Ruling out | Engine | Model | Failing tests |
| --- | --- | --- | --- |
| 2 | 447 passed, 1 failed | 210 passed, 4 failed | `two_fixed_things_tied_together_are_one_place_at_the_winners_numbers`; `what_the_relations_make_one_is_stored_as_one_...`; `every_tracked_part_round_trips`; `every_saved_file_main_opens_opens_the_same_here`; `the_lever_fillet_builds_to_the_hand_figure_...` (2 of 88 cells refused) |
| 1 | 447 passed, 1 failed | 210 passed, 4 failed | `a_held_arc_is_refreshed_whole_or_not_at_all`; `making_one_equal_circle_tangent_...`; `what_the_relations_make_one_...`; `every_tracked_part_round_trips`; `every_saved_file_main_opens_...` |

## The merge (step 2)

- **The resolution I read** (`git show 45e95bb1`):
  - `build_merged` returns `Rows`, and settle's `verify_pose` takes `&rows`.
  - Freedom, redundant and failing still come from the unmerged system, through `main`'s `Rows::user` and `Rows::of`.
- **`trim2`'s tables on this head:**
  - trim_meetings 32/0, including holds_table (447 cells: 419 saved, 27 refused with the old bytes).
  - opens_as_main 3/0, sketch_tools 44/0, sketch_file_roundtrip 7/0, opening_quietly, one_pose and sketch_miss all pass.
- **`trim2`'s faults put back:**

| Fault | This head | `main` |
| --- | --- | --- |
| A: the drag retry of 61832373 taken out | holds_table's one-step drag fails, "1039 went, 46 refused" | the 46 of 1085 its commit names |
| B: `Rows::user` back to one row per relation | 10 tests of trim_meetings fail | the same 10 fail (`z2/faultB-main.log`) |

## 798c311f (step 3)

### (a) Solver work per edit

Counts per edit, `main` against this head: calls / iterations / row evaluations, and head settles/second settles.

| Sketch | Edit | main | head | head settles/second | Factor (row evaluations) |
| --- | --- | --- | --- | --- | --- |
| channel #3 (291) | relation (refused) | 7 / 125 / 53472 | 7 / 125 / 53472 | 0/0 | ×1.0 |
| channel #3 | size ×1.01 | 5 / 41 / 17847 | 13 / 47 / 22104 | 1/0 | ×1.2 |
| channel #3 | Trim (refused) | 4 / 10 / 6076 | 4 / 10 / 6076 | 0/0 | ×1.0 |
| channel #3 | drag tick (10 points) | 1 / 1 / 387 | 11–17 / 8–41 / 6188–18224 | 2/0–1 | ×16 to ×47 |
| bracket #9 (21) | size | 7 / 20 / 1055 | 9 / 20 / 1125 | 2/1 | ×1.1 |
| bracket #9 | Trim | 1 / 0 / 29 | 1 / 0 / 29 | 2/1 | ×1.0 |
| bracket #9 | drag tick | 6–10 / 0 / 166–266 | 6–10 / 0 / 166–266 | 2–4/1–2 | ×1.0 to ×1.4 |
| bushing #1 (18) | size | 5 / 10 / 318 | 10 / 11 / 408 | 2/1 | ×1.3 |
| bushing #1 | Trim | 1 / 0 / 17 | 2 / 0 / 34 | 2/1 | ×2.0 |
| bushing #1 | drag tick | 2 / 0 / 36 | 4–6 / 0 / 72–110 | 2–4/1–2 | ×2 to ×3 |
| four-trim-main #1 (18) | relation (refused) | 3 / 0 / 68 | 13 / 103 / 2301 | 2/0 | ×34 |
| four-trim-main #1 | size | 3 / 110 / 3242 | 5 / 210 / 5363 | 1/0 | ×1.7 |
| four-trim-main #1 | Trim | 1 / 0 / 20 | 11 / 103 / 2067 | 2/0 | ×103 |
| four-trim-main #1 | drag tick | 1 / 0 / 22 | 5 / 200 / 4163–4365 | 2/0 | ×190 to ×198 |

Not measured:
- An added relation that is taken: none of up to 60 candidates was accepted on these sketches.
- Seconds: N-078 asks for counts only.

### (b) What the second settle moves

- Over the trim tables (8205 second settles, holds table included) and my probe's 41:
  - Largest move of a held point: 4.02e-10 mm.
  - Largest move of any other point: 2.29e-12 mm.
- The dragged points land as on `main`: the same miss to the cursor on both builds, point for point.
- No visible move.

### (c) With 798c311f's second settle taken out

Only `holds_table`'s "Arc+Arc held End/End, SizeChanged: reopened differently" fails (1 of 447 cells). Nothing else fails in trim_meetings, opens_as_main, sketch_file_roundtrip, sketch_tools, one_pose, sketch_miss or opening_quietly.

## Step 4: the 288 opens-as-main cells, opened and saved on this head

- 276 save to their own bytes.
- 12 differ only in pose numbers. The largest move is 9.04e-10, in CircleArc_PointOn_tangent_fixed_Ordinary: the circle's free radius, stored 10.0, written 9.999999999095694.
- The others move by at most 1.1e-11.
- A second save is the same bytes as the first in 288 of 288. The rule "a save of this build reopens as its own bytes" holds for these Tangent cells as this build writes them.

## Step 5: the corpus list

- Taking one line off fails with "not listed".
- Changing one recorded number, even by 2e-9, fails.
- Volume lines:
  - knob and flange: the new figure is the nearer to the hand figure (part 1).
  - pillows, 74 edges for 76: split edges are now whole. Two 9.43 mm halves are one closed 18.86 mm edge, and two 160 mm edges are merged (`exact2-pillow-edges-*.txt`).
  - cap and pillow-h60: no hand figure worked.
- Ten files on both builds: not run (time).

## Step 6: the link's R2 fillet

The sizes, from `link-r2-fails.solid`, as built:
- Web: a belt of R1 = 25 at 0 and R2 = 12 at 140, Mid Plane 6.
- Big boss Ø50 × 20; small boss Ø24 × 14, which follows the web's end to x = 140.
- Bores Ø22 and Ø12, through.
- Window: a slot 30 × 10 (378.540 mm2), through.
- cos φ = (R1 − R2)/d = 13/140.

**V0**, the Cut 1 stage:
- A_web = (2π − 2φ)R1²/2 + 2φR2²/2 + (R1 + R2)·√(d² − 13²) = 6410.290606.
- V0 = 6·A_web + π·25²·14 + π·12²·8 − π·11²·20 − π·6²·14 − 6·378.540 = 58112.538277.

**Each fillet** is a surface of revolution about its boss, cut off by the web's side planes:
- For one side of one boss: V = ∫ from Rb to Rb + r of h(ρ)·Θ(ρ)·ρ dρ.
  - h(ρ) = r − √(r² − (Rb + r − ρ)²).
  - Big boss: Θ(ρ) = 2(φ − acos(25/ρ)).
  - Small boss: Θ(ρ) = 2(π − φ − acos(12/ρ)).
- Integrated numerically (Simpson, converged at 1e5 and 4e5 steps). At r = 2: big 57.1358670, small 30.3310427 per side.
- Total = V0 + 2·(big + small) = **58287.472096 mm3**.
- The same formula gives R3 = 58498.080433 against the designer's 58498.064.

| Figure | Value | From mine |
| --- | --- | --- |
| My hand figure | 58287.472096 | — |
| This head | 58287.470977 | −1.12e-3 |
| Designer | 58287.464 | −8.1e-3 (rounded too soon) |

**The hidden window on this head**, binary .worktrees/reviewB/target/release/solid at 798c311f, on a copy:
- "checking exact geometry" cleared, and Fillet 1 builds with 4 edges.
- Properties: "177 x 20 x 50 mm, volume 58287 mm3", "Mass 58.287 g": 5 significant digits, no approximate mark.
- The file is untouched.

`main`'s window on this file: not run.

## Step 8: runs

`trim2`'s and the ruling tables above are on my instrumented copy. The model crate whole (plain and with SOLID_SKETCH_COMPARE=1), the engine whole on an uninstrumented build, and volumes.sh were not run (time).

## Probes not run, and why

All for time, about 75 minutes:
- Step 5: ten files on both builds with volume and exact flag; hand figures for cap and pillow-h60.
- Step 7: rz_probe over the corpus with the 2026-12-06 files.
- Step 8: the whole runs.
- The link on `main`'s window.
- An accepted added relation (my probe found none to accept).
- Replay of finding 5.

---

## The architect's reading and call (received 05:01; written 05:04)

- **Replayed and held:** the reviewer's findings 1, 3 and 4 of the first part are
  repaired (each ruling taken out fails tests now); the merge's conflict is resolved as
  `trim2` needs it (its tables pass; two of its faults put back fail the same tests as on
  `main`); the second settle moves a held point by at most 4e-10 mm; the corpus list
  fails when a line is taken off or a number moved by 2e-9.
- **Finding 2 holds the merge, and that is my call, not the letter's.** A drag tick on
  the channel's sketch costs 16 to 47 times `main`'s solver work, and on a small sketch
  whose settle cannot reach the floor 190 times (two settles run to their cap at every
  tick and are thrown away); a Trim there 103 times; a refused relation 34 times. Drags,
  relations and Trims are solved on the UI thread. No number is wrong, so the definition
  of clean is met on this point; rule 4 (the UI thread never blocks) is not, and the
  cause is one decision that can be put right without touching what the repair is for:
  **the settle (N-119) was put into every solve, and it belongs only to a pose that is
  stored.** A tick of a drag, a refused edit and a trial store nothing.
- **Finding 1 does not hold it, by N-126** (the repair of a wrong part is not held behind
  a change of words; the filter's round answers it). But it is not to be blessed in
  silence: the branch rewrote six expectations (the hand-back said the file was
  `main`'s: it is not), three of them to a sentence that names a relation outside the
  conflict. They become a kept, named fault in the test (as the kernel's kept faults
  are), and the changelog lists it.
- **Finding 3** (288 cells lost their byte check for the sake of 12): narrowed.
- **Finding 4** (the link's 2 mm boss fillet: exact at 58287.470977, the reviewer's hand
  figure 58287.472096, 1.1e-3 apart; the designer's 58287.464 was rounded too soon): the
  window writes "58287 mm3"; no digit written is wrong. Listed for the fillet's next
  round with the formula (in the report above), not for this branch.
- **Back to the engineer** for one round on the settle's place and cost
  (`exact2a-round2-brief.md`); then reviewer Z reads the delta, with the counts.
- **Not run by the review** (time): the corpus probe over the whole tree, the whole
  crates, ten files on both builds, the cap and pillow-h60 hand figures, the link on
  `main`'s window. The reviewer's solver counters and its cost probe are kept
  (`review-z2-work/instrument.py`, `rz_cost.rs.txt`).
