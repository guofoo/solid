# Review Z, third read: `exact2a` at 3fbb9351

Reviewer Z, 2026-12-06, 12:50 to about 14:05 (times from `date`). Read-only. Nothing was changed
or committed in any checkout. My private copies are in my scratch folder `reviewZ`:
- `h3`: 3fbb9351, with my counters, a run-time switch `RZ_G1_OUT` and an `RZ_RECHECK_LOG` print;
- `m2`: bc746045, `main` as counted in round 2, with the same counters;
- `t7`: the trial-merged tree 5050af04, made a git repo for `git ls-files`.

The binary on the window is the worktree's own build at 3fbb9351 (`cargo build --release`, 21 s,
nothing else changed).

## Verdict: Not clean

Of the four findings of round 2, three are repaired as asked and one is held as a named kept
fault. On the head itself I found no wrong part, no wrong number and no lost work.

The trial-merged tree 5050af04 fails one tracked file. That tree is the one that will reach
`main`, and the failure is an N-130 case: a file under a folder that a recorded corpus covers.
`crates/model/tests/step_seams/lever-firstround.solid` came from `main`'s step2 (6a4b03c2) and
is not on 3fbb9351. On the trial tree, `every_tracked_part_round_trips` fails on it, plain and
with `SOLID_SKETCH_COMPARE=1`: "same-version save changed the original bytes". Opening it settles
two sketches (items 0 and 2 of the file), and the save moves 14 pose numbers by at most 7.50e-11
mm. The save opens unmarked, with no note, and a second save is byte for byte the first. So the
part is right, but the merge as it stands is red. The file needs the same treatment as the 12
moving cells (held to its own text with its largest move), or it must be shown why it should
not move.

## 1. Finding 2 replayed with my counters (G1, G4)

My counters are global atomics, kept apart from the engine's. A call is counted as one
`System::solve`. Rows are iterations.max(1) times the constraints.

| sketch | step | `main` calls/iter/rows | head calls/iter/rows | settles (second) |
| --- | --- | --- | --- | --- |
| channel (291) | inspection | 1/0/387 | 1/0/387 | 0 |
| channel | refused relation Horizontal(1) | 7/125/53472 | 7/125/53472 | 0 |
| channel | trim, refused | 4/10/6076 | 4/10/6076 | 0 |
| channel | drag tick (5 points) | 1/1/387 each | 1/1/387 each | 0 |
| channel | drag end | 1/1/387 | 10/11/6197 (3 points), 11/27/12405 (2) | 2 (1) |
| channel | size x1.01 | 5/41/17847 | 12/47/21717 | 1 (0) |
| channel | size x0.99 | 5/19/9165 | 12/25/13035 | 1 (0) |
| four-trim-main | inspection | 1/0/22 | 1/0/22 | 0 |
| four-trim-main | refused relation | 3/0/68 | 3/0/68 | 0 |
| four-trim-main | size x0.99, refused | 3/110/3242 | 3/110/3242 | 0 |
| four-trim-main | size x1.01, taken | 3/110/3242 | 6/130/3683 | 1 (0) |
| four-trim-main | trim, taken | 1/0/20 | 11/23/531 | 2 (1) |
| four-trim-main | drag tick | 1/0/22 each | 1/0/22 each | 0 |
| four-trim-main | drag end | 1/0/22 | 7/40/925 (4), 8/50/1083 (1) | 2 (1) |
| bushing | inspection, refused relation | 1/0/18, 3/0/56 | the same | 0 |
| bushing | trim, taken | 1/0/17 | 2/0/34 | 2 (1) |
| bushing | size x1.01 / x0.99 | 5/10/318, 5/12/374 | 9/11/390, 9/15/502 | 2 (1) |
| bushing | drag tick | 2/0/36 each | 2/0/36 each | 0 |
| bushing | drag end | 2/0/36 | 4/0/72 or 73 | 2 (1) |

What this shows:
- G1 and G4 hold. A tick, an inspection, a refused relation, a refused size and a refused Trim
  settle nothing. They cost what `main` costs: calls, iterations and rows are equal in all 47
  steps.
- A taken edit and a drag's end settle once, plus at most the one second settle that G3 allows.
- The drag end is the largest new cost: x16 to x32 of `main`'s rows on the channel, about one
  6000 to 12000-row solve at release. It runs once, at release, on the window's thread. On the
  channel that is the work of 16 to 32 ticks.

`settle_cost` on h3 passes: "52 steps that store nothing, 50 stored edits; 0 failures". Its
`main` figures are exactly mine from bc746045 (channel tick 1/1/387, size 5/41/17847, refused
relation 7/125/53472). The table is generated from lists in `support/settle_cost.rs`:
- relation candidates per line;
- sizes x1.01 and x0.99 per driver;
- Trim at each line's midpoint;
- drags of the first 10 points.

Stored edits above twice `main`'s rows are held by a named list (`HELD`), each entry with its
reason.

G1 out: I switched it off at run time in h3. Every solve settles again, as it did before
f87200f7. `settle_cost` then fails 120 checks:
- 47 on steps that store nothing (the engineer's 47 exactly);
- 50 on "a stored pose settles once";
- 23 over a held figure or not held.

The engineer reports 124. My way of taking G1 out differs from theirs (I settle every solve
that is not yet settled), and that accounts for the 4.

## 2. The settle after the checks (questions a, b; dc889a8a)

The code: after the edit's checks (explicit relations added, the Revolve axis, a section's input)
pass on the solved pose, `settle()` runs. If the settled pose fails the same checks, the solved
pose is stored instead. `settle()` returns None and keeps the solved pose when nothing moved, or
when the settled pose fails `try_profile` or outline `validate()`.

My probe: in h3, `edit_sketch` writes one line per edit to `RZ_RECHECK_LOG`: "unmoved", "passed",
or "FAILED <reason>" for the settled pose against the checks.
- (i) Fifteen model test crates: `settle_cost`, `fully_fixed_edits`, `trim_meetings`,
  `sketch_tools`, `sketch`, `sketch_more`, `sketch_review`, `dimensions`, `sketch_holes`,
  `ties`, `outlines`, `revolve_axis_edits`, `sweep_loft_draft`, `part_references` and
  `replace_reference_parts`. All passed: 11,768 edits, of which 1,693 had a settle that moved
  and 0 failed the re-check.
- (ii) The whole model suite, cut by my 590 s timeout after 9 crates, alphabetically through `delete_table`: 153 passed, 0 failed. 449 edits, of which 1 moved and 0 failed.
- (iii) A near-tolerance probe (`rz_near.rs`). A four-sided outline: a line, a line, an arc,
  a line. One corner is off square by d, and the arc's top is off by d. d takes 12 values from
  0 to 1e-5, closed and open by d. On each I added in turn:
  - Fix;
  - Horizontal;
  - two Verticals;
  - a Tangent at each end of the arc (a tangency at the edge of its reach);
  - two Lengths, to the edge of fully constrained.

  Then I typed the driving size x(1+d), x(1-d) and x1.5. On each of the 12 closed outlines, and on the d = 0 open case (which is the same outline), all 11 steps were taken and the sketch ended fully constrained: 143 edits, 156 passes through the settle point, of which 47 moved. 0 re-checks failed and 0 fell back. An outline open by d, for any d from 1e-13 up, is refused by `sketch_add` itself (no curves are added), so "ends that meet within the limit" cannot be reached that way.

**None in 12,373 tries**, of which 1,741 were settles that moved. That covers every edit of (i) to (iii) that took a settle that
moved. The fallback (the solved pose stored instead) never fired.

When the fallback does fire, the stored pose is the solved pose, unsettled. A point that two
relations hold is then stored as two numbers again, a hair apart, within the solver's
tolerance, as on `main`, not as one place (N-119). The same is true when `settle()` declines
because `try_profile` or `validate()` fails. This is by design of dc889a8a, and the next
opening settles it. My tries never reached it.

## 3. The pose that follows the part (question c; 8ba5e650)

Counted with my counters and the name of the thread each settle ran on:
- **Lever** (`by-hand-9/parts/lever-changed.solid`; Sketches 2 and 3 follow the part):
  - Sketch 1's first size x1.01, on the editing thread: 1 settle (the edit's own), 7 calls,
    16 iterations, 483 rows. No reference settle ran on the editing thread.
  - The build that follows, on the display worker (thread `solid-refine`, 2 answers): 6
    settles, 26 calls, 0 iterations, 204 rows. That is three settles for each of the two
    following sketches, not one a build. The final answer was a refusal, "The face of
    Extrude 1 is 0.18 mm wide beside this edge. A 3 mm fillet needs 3 mm.". My size edit
    caused it, so I take the extra evaluations to be the refusal's fallback build. I did not
    trace it.
- **Link** (`by-hand-10/parts/link.solid`; Sketches 2, 3 and 4 follow the part):
  - the size edit on the editing thread: 1 settle, 7 calls, 17 iterations, 425 rows;
  - the build (2 answers, final exact, volume 69673.437802): 3 settles, one for each
    following sketch, 13 calls, 0 iterations, 102 rows, all on `solid-refine`.
- **Repick**, on the editing (window's) thread. The largest sketch in the tracked parts that
  follows a part is the channel's item 3: 291 relations, 148 points. One `settle_to_store` on
  its held geometry costs 7 calls, 6 iterations and 3870 rows, and ends NotConverged. `main`
  does no settle there. That is the work of about 10 drag ticks of that sketch, once, at the
  repick.

  I measured the settle directly on the geometry a repick stores. I did not drive
  `replace_part_edge`, which needs a pick on a built body.

## 4. Finding 3 (question d; fc0cb125)

Confirmed by count:
- I opened and saved, on h3, the 288 cells of `fixtures/opens-as-main/cells`. 276 save to
  their own bytes and 12 differ, and a second save equals the first for all 288.
- The 12 that differ are exactly the 12 names of `MOVING_CELLS`, and my measured largest move
  of each equals its listed figure (from 1.78e-14 to 9.04e-10).
- `sketch_file_roundtrip` holds each listed cell to its own figure: it fails if the move is 0
  or above the listed one. `is_old` admits only those 12 among the cells, and the other 276
  keep the byte check of a product file.

## 5. Finding 1 (question e, G5; b8613936, dc889a8a)

- `fully_fixed_edits` passes on h3: 2384 rows, 262 refused, 3 kept.
- The three 12+ rows are judged true by `the_channels_angle_5_sentences_are_judged`, and
  `main`'s 12+ sentence is judged false.
- The three 12- rows that name Length 7 are on `KEPT_FAULTS` beside `main`'s sentence. The table
  test fails with "a kept fault says main's sentence again" when one returns to it, and the
  count check ties the list to the table.

Is the judge independent? Mostly, yes. `minimal()` does not use the conflict search or its
sentence-building code. It changes the driver's value on a copy of the geometry with the part's
holds, keeps every unnamed row, and asks `solve_in_place` whether the named set holds, and
whether each set with one relation left out holds. It does use the same solver: a conflict the
solver cannot resolve would be judged by the code under test. For a three-or-four relation
set that is a fair judge.

The changelog's words: under v0.34.2, "Known problem, kept as a named fault in
`fully_fixed_edits`: on the channel, Angle 5 set 10% lower is refused with a sentence that also
names "Length 7 = 3 mm", which plays no part in the conflict. v0.34 names only Angle 1, Angle 5
and the Parallel." A designer can match that to what they see: the dimension name, the
direction of the change and the extra name in the sentence. It does not say which file. "On
the channel" is enough for a reader of the notes.

## 6. The 43 notes of 3fbb9351

The rule is `main`'s, not a list of names: the exemption is exactly the negation of `main`'s
byte-check condition in `every_tracked_part_round_trips` (b58f70b7, lines 26 to 30): opened
modified, unknown fields, `pattern_previews`, or a different `version` on save.

On the trial tree, with a print in that branch, 43 corpus files take it, the number the commit
gives. All 43 are under `docs/notes/`, and none is from by-hand-11:
- 21 are `version 29 -> 19`;
- 19 are `version 29 -> 14`;
- 1 is `29 -> 28`;
- 1 is `25 -> 14`;
- 2 are modified on opening, at the same version.

The unit test's `channel-moved.solid` takes it too, and is refused as it should be.

Each of the 43 is held to a second save equal to the first, and all 43 do that. Each is also
held to a pose move under 1e-6 where the pose keys agree, and they agree for all 43:
- 41 have no sketch pose numbers;
- the other 2 hold 118 and 40, and move by 0.

## 7. The trial-merged tree 5050af04 (N-130)

| run | `opens_as_main` | `sketch_file_roundtrip` |
| --- | --- | --- |
| plain | 3 passed | 6 passed, 1 failed |
| `SOLID_SKETCH_COMPARE=1` | 3 passed | 6 passed, 1 failed (the same) |

`every_tracked_part_round_trips` checked 1172 tracked files:
- 378 product files saved to their own bytes;
- 794 old files held to `main`'s save, the largest move 1.98e-7 (by-hand-4
  `pillow-h60-approx.solid`);
- 21 sketches kept their first pose;
- 1 failed: `crates/model/tests/step_seams/lever-firstround.solid`, as in the verdict.

The 32 files of `docs/notes/2026-12-06/by-hand-11/parts/` (30 `.solid`, 2 `.step`) all pass.
None needed the exemption of item 6: none printed in it.

`CHANGELOG.md` in the trial tree has 2 conflict marks, as the brief says. I did not read it as
a record.

## 8. The window (hidden, `--remote`, copies of by-hand-11's files; head binary)

**`shaft-built.solid`**
- It opened with no "*". Fillet 1: "95 x 30 x 30 mm, volume 48083.4 mm3", as the session
  reports.
- Edit Sketch 1 (fully constrained): no "*". I dragged the end corner (Point 7) 30 px.
  "Point 7 is fully constrained. Sketch 1 is fully constrained". Nothing moved and no "*"
  appeared.
- I typed Length 6 25 -> 27: "Length 6 = 27 mm. Sketch 1 is fully constrained", and "*"
  appeared. After the build: "97 x 30 x 30 mm, volume 48988.18 mm3". By hand,
  48083.398 + pi·12²·2 = 48988.177.
- Undo: "*" gone, 48083.4.
- Sketches 2 and 3 opened fully constrained, and no "*" appeared.
- quit, and the copy is byte for byte the original.

**`hinge-built.solid`**
- It opened with no "*". Chamfer 1: "60 x 8 x 44 mm, volume 7636.894 mm3", as the session
  reports.
- Sketches 1 and 2 are both fully constrained. To drag an under-constrained sketch I deleted
  Length 2 (40) of Sketch 1: "Removed Length 2. Sketch 1 has 1 degree of freedom left", and
  "*" appeared.
- I dragged Point 4 (top right) up: "Point 4 at (30, 24), as far as the constraints allow",
  area 2880 = 60 x 48. The rectangle grew evenly about its midpoint on the origin. The width
  (60) and the centre did not move, and nothing else moved.
- Undo, Undo: "*" gone, "Fully constrained", area 2400.
- I typed Length 1 60 -> 62. Volume 7871.887. By hand: 7636.894 + 2·40·3 (the plate) − 2π
  (the pin's quarter-round groove now runs 26 mm, not 24) + the chamfer of the right rim, which
  is now only the plate's quarter arc at x = 31 (1.7017 − 1.7017/4) = 7871.887.
- Undo: "*" gone, 7636.894.
- quit, the copy unchanged, and `pgrep` finds no app of mine.

The chamfer's right rim moving from the knuckle's full ring to the plate's quarter arc is the
pick name following the end face. That is not this branch's work, and I note it only.

## 9. Finding 4 (the link's R2 fillet)

Nothing new. I did not re-measure it.

## Runs

Mine, all on private copies:
- `rz_cost3` on h3 and m2: 47 steps each, the table in item 1.
- `settle_cost` on h3: 1 passed; with G1 out: 120 failures.
- 15 model crates on h3 with the re-check print: 260 tests passed, 0 failed.
  - `fully_fixed_edits`: 2 passed;
  - `trim_meetings`: 32 passed, `holds_table` among them;
  - `settle_cost`: 1 passed;
  - `revolve_axis_edits`: 6 passed;
  - `dimensions` 14, `outlines` 11, `part_references` 35, `replace_reference_parts` 9,
    `sketch` 8, `sketch_holes` 12, `sketch_more` 35, `sketch_review` 21, `sketch_tools` 44,
    `sweep_loft_draft` 21, `ties` 9.
- The whole model suite with the print: cut at 590 s after 9 crates, 153 passed, 0 failed, 2 ignored. This is not a full run; I relied on the engineer's 817/0.
- `rz_follow`: lever, link and the channel's settle.
- `rz_probe` on the 288 cells (h3) and on the 43 exempted notes (t7).
- `rz_near`: 1 test, 143 edits, 156 settle points, 0 re-checks failed.
- t7 `opens_as_main` and `sketch_file_roundtrip`, plain and with the comparison; one extra run
  of the latter with a print.
- The window: 2 sessions, item 8.

The engineer's runs, which I relied on and did not repeat:
- engine 449/0;
- model 817/0 (4 ignored), plain and with the comparison;
- app 941/0 (4 ignored);
- volumes, 39 as recorded;
- 30 demos that sketch or drag.


## Not run

- A real repick through `replace_part_edge`, on the window or in a test: I measured the settle
  it performs directly, item 3.
- Why the lever's build settles three times for each following sketch: not traced.
- A Revolve-axis case for item 2: no profile touching its axis within the tolerance was built.
- The window on the trial tree: only the head binary was used.
- The changelog of the trial tree: conflict-marked, not read as a record.
- Finding 4: not re-measured.

## The architect's reading (13:35)

- **The head alone is clean, and this is the read N-101 asks for**: no lost work, no
  wrong part or number, no sentence that became false; the four findings of the second
  read are repaired or kept as said; the work on the window's thread for a tick, a
  trial, an inspection and a refusal is exactly `main`'s.
- **The trial merge with today's `main` is red on one file**, which is the case N-130 is
  about and why the reviewer was asked to run it: `step2`'s fixture
  `crates/model/tests/step_seams/lever-firstround.solid` was saved by a build without
  the settle; opening it here settles two sketches and its save moves 14 numbers by at
  most 7.50e-11 mm. It opens unmarked and its second save equals its first. That is the
  branch's designed behaviour for a file saved before it (N-119); what is wrong is that
  the corpus test holds this file to its bytes. It is held like the 12 cells that move:
  by name, to its own largest move.
- A drag's end costs 16 to 32 times `main`'s row evaluations on the channel's sketch,
  once per drag: that is the one settle N-132 puts there. Accepted.
- Back to the engineer for the merge of `main`, this one entry and the runs on the
  merged head (the model's, the engine's and the app's whole crates, the volumes, the
  sketch demos). The delta after that is a merge and one entry of a test's list: I read
  it myself; no third reviewer's round is spent on it.
- For the integration of the other branches (N-069): a `.solid` fixture saved by a
  build without the settle, added under a folder the model's corpus tests read, will
  fail the bytes check once `exact2a` is in. `step3`, `refgone` and `status1` each add
  fixtures: the integrating engineer checks each.
