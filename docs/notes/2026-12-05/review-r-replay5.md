Clean

# Review R, fifth read: `holes6` at `66fa1411` (with the delta to `ff15c1f4` read at the end)

Reviewer R, Claude, read-only. Worktree `.worktrees/tester` detached at `66fa1411`, built
(exit 0). Started 18:54 (date). Every probe ran on the hidden window, started by its own
driver with private data and lock folders, and every app was stopped with `quit`. Probes
are in `reviewR/probes/` and `reviewR/x2/`, and logs are in `reviewR/logs/replay5/`.
Frozen `main` is `main-bin-5cf94c13/solid`.

**Verdict.** I found no loss of work and no wrong part or number, and nothing a saved file
loses or changes, at `66fa1411`. The delta to `ff15c1f4` I read but did not run.

## Findings, worst first

None of these holds the merge.

1. **A breach of the rules by me (process, CONFIRMED).**
   - At 20:12, to put back findings 2 and 3, I typed `patch -R`. In this shell `patch`
     is an alias for `npx patch-package`.
   - npx fetched `patch-package@8.0.1` from the npm registry into `~/.npm/_npx/` and ran
     it. It failed ("no package.json found") and changed nothing.
   - That was a network request and an install, which the brief forbids. No project data
     or owner details went into the request beyond npm's own client headers.
   - I used `git apply` for the put-backs from then on. The cached package is still in
     `~/.npm/_npx/1a782c0cdc01f9d4/`, and I did not remove it, since it is outside my
     folders.
2. **A row selected while the opened file is still building loses the reason it failed
   (small, UI words, CONFIRMED 4 of 4, and on the frozen `main` 4 of 4 as well).**
   - Steps: open `reviewR/nest/nest-mir-fail.solid` (W's `mirror-fillet.solid` with the
     fillet at 15 mm, so it fails), then press the row "Feature 2" at once (`nestseq.py`).
   - The status runs "Selected Feature 2", then "Feature 2 could not be built: The
     triangle model could not verify the 15 mm fillet. Press …", then "Feature 2 failed
     and is left out. Every other feature of Part 1 is built".
   - The opening notice takes the place of the selection's receipt and of the reason.
     It is the class of finding 3 (a notice replacing a receipt) for a tree selection
     during the first build. It is not this branch's regression, and it is not a wrong
     number.
3. **The section measure is exact in method, but outside its reach the old Boolean
   fallback remains (a limit, SUSPECTED only).** The measure returns `None` for a recess,
   a stock that is not exact, a slanted or round wall, or drills that are not parallel or
   not equal in length. `removes_material` then still decides from a built volume, and
   triangles can make that "under 0.0005". I tried every such route I could build
   (counterbores beside a tangent bore, a stock that is not exact, turned copies). Each
   gave the right count and a volume matching the hand figure, so I have no failing
   case.
4. **The timing table at `66fa1411` accepts a refusal carrying the kernel's status
   (small; closed at `ff15c1f4`).** I replicated the predicate of `6f960fdb` on sample
   sentences:
   - It rejects the wrong size ("A 3 mm fillet needs 3 mm" in a 2 mm cell) and the old
     mesh sentence ("A 2 mm fillet does not fit.").
   - It passes "The exact kernel reports that the 2 mm fillet does not fit (Fillet Corner
     Error: Corner Edge Computation Failure)". `ff15c1f4` adds the status check and a
     test for it.
   - Neither version checks the width figure itself: "…is 9 mm high beside this edge. A
     2 mm fillet needs 2 mm." passes. The old table checked no figure either.

## My four findings on the new head

1. **Finding 1 (wrong count): gone.** I reran the chain probe on the hidden window: Linear
   Pattern 13 mm × 3 of Row 5, then Mirror on the Right plane (`chain1.py`, then
   `look4.py`). The window now reads "10 of 12 holes cut" and "80 x 20 x 40 mm, volume
   62682.333 mm3". The body is exact. The sentence names only the two drills at x = 0
   ("lands in the opening bounded by the left of Pocket tool and removes nothing"), and
   the drill at x = -6 is counted. The fourth read had 9 of 12 and about 62690.
2. **Finding 2 (the receipt invariant skipped while a file operation was pending): gone
   in the code.** `eb11b567` drops `self.s.file.is_none()` from the condition in
   `replies.rs`, and a counter of checked receipts lets a test see the check run during a
   Save. The app's whole crate ran with `SOLID_COUNT_STATUSES=1` (see the runs).
3. **Finding 3 (Save's "Saved …" replaced by a later build notice): gone.** Probe
   `side4b.py edit-circ-save` (whole statuses): the statuses are "Spacing 21 mm", then
   "Waiting for the body of Row 5 before running the command", then "Saved …". The final
   status is "Saved …", the title is clean, and the file holds spacing 21.
4. **Finding 4 (the stop varying in "Waiting for the body … command"): what I saw was my
   probe's cut, as the engineer says.** "Waiting for the body of Circular Pattern 1
   before running the command" is 69 characters. My fourth-read probe deduplicated the
   whole statuses and then cut each to 70. A longer status that continues with
   ". <more>" therefore printed as "…command.", and the whole sentence printed as
   "…command". On this head, with whole statuses printed (`side5b.py`), the sentence
   appears in one form only, without a stop, and only one writer issues it.

## The hand figure, settled: 62682.333 is right, and my 62682.31 was wrong

I worked it again in closed form rather than by my fourth read's midpoint integration.
The method slices along x, splits at every circle end, at the midpoint between
overlapping centres (where the higher arc changes) and at the pocket walls (|x| = 5), and
takes the exact antiderivative of sqrt(r² − u²) on each piece. The drills (r 2, 5 deep) are
at -26, -20, -13, -7, -6, 0 (twice), 6, 7, 13, 20 and 26. The union's area outside the
pocket is A = 103.533354 mm², so the volume is 63200 − 5A = **62682.333**. The
engineer's closed form agrees to 1e-9: 7 whole drills, plus (πr² − C(1)) for 6,
(πr² − L(1)) for 7, and (πr² − L(1) − C(1)) for -6 (7.506 mm³). My 62682.31 came from the
midpoint rule (step 2e-4), whose error at the circle ends is O(h^1.5) per end, times 22
ends. The x = -6 crescent figure (7.506) was right. On the window the exact body reads
62682.333, which is the display worker's final answer.

## Finding 1's measure (`section.rs`): what it is and where it stops

**What it computes.** It is exact in method, with only rounding error. Between
consecutive heights at which the stock changes, it takes the area of the new disk less
the earlier disks, within the material, by Green's theorem. That area is built from
circle arcs (analytic) and wall segments, and each piece is kept or dropped by testing its
midpoint (material is found by a ray cast). Layer area times layer height gives the
volume, and the result is compared strictly with `COUNTED_MM3` (0.0005).

**Where it returns `None`.**
- A recess (counterbore or countersink), or a clearance.
- A stock mesh that is not exact.
- Face boundaries that do not match the face info.
- An earlier drill with a different axis or length, or one that does not start on the
  same plane (h ≠ 0).
- A stock face within reach that is neither along nor across the drill (a round face, or
  any slanted plane).
- A plane wall with curved trims.

On `None`, `overlap` falls back to the old Boolean `removes_material`, as before. That
function still answers "removes nothing" when the triangles give a volume under the
allowance (the class of the old fault), and it returns an error, not "nothing", only when
no volume can be had. **So the fallback route by which a wrong "nothing" can come still
exists, outside the measure's reach.** I could not make it give a wrong answer (below).

**What I ran at its limits, on the hidden window** (`ten.py`, `tenw.py`, `tenq.py`; parts
in `reviewR/ten/`).
- **Just under and just over the allowance.** Row 5 of a Hole 0.05 deep, with copies
  0.002, 0.0024, 0.0026 and 0.003 mm apart, removes 0.00040, 0.00048, 0.00052 and
  0.00060 mm³ by hand.
  - The window gives 1 of 2, 1 of 2, 2 of 2 and 2 of 2. The two left out read "can remove
    less than 0.0005 mm3, by the bound on its cutter".
  - Volumes are 63199.372, 63199.372, 63199.371 and 63199.371, matching the hand figures
    (decided by the bound route, before the section).
- **Touching along a line (the table's Touching cells) and at a point.** Two and three
  drills 4 mm apart are counted (2 of 2, 3 of 3). The volume reads "about 63874.3"
  (hand 63874.336) and "about 63811" (hand 63811.504).
- **Two drills and a pocket at once.** The x = -6 drill of finding 1 is one. In p07 the
  drill at -19 lies between -20 and -18 and is counted, which is correct.
- **A blind copy whose floor lies in an earlier cut.** Every copy over the pocket (floor
  at y 15, pocket floor at y 12) is left out as "lands in the opening", which is correct.
  Copies partly over the pocket (x = ±4, ±6, 3.75) are counted with their caps.
- **Counterbore.** The measure does not apply here. Row pairs whose first bore (d6) is
  tangent to the pocket wall, with spacings of 0.5, 1 and 2 mm (`cb-*.solid`), give
  2 of 2 cut. The window reads about 63110, 63100 and 63079, and the hand figures are
  63110.485, 63099.656 and 63079.075. My fourth-read set of counterbore and countersink
  parts (`cbore-overlap-5`, `roundseat-*`) is unchanged.
- **A copy that is not parallel** (Circular Pattern about X through the drills' entry
  line, turned 3° and 0.05°).
  - Both give 2 of 4. The turned -20 drill is counted and both copies at x = 0 are in the
    pocket.
  - At 3° the window reads 63134.353 (exact), and a grid integration of the turned
    cylinder gives 63134.362 at its finest, converging down.
  - At 0.05° the window reads "about 63140", and the hand figure is about 63137.12.
- **A stock that is not exact** (two touching drills elsewhere first, so `mesh.exact`
  may be false). Finding 1's part, p03 and p06 give 10 of 12, 4 of 6 and 8 of 12, all as
  by hand. The volumes read about 62560, 62853 and 62670, against hand figures of
  62556.670, 62853.425 and 62669.951. The words change to "lands in an opening of the
  part".
- **A copy over a round face** (`round-face-circular4`, `roundseat-*`): unchanged and
  right (step 6).

**Ten parts of my own** (Row, Linear, Mirror, Circular of 2 about Y, and their nestings;
all drills on z = 0 over the pocketed block). The counts and the holes named are all as by
hand, and every exact volume equals the hand figure to 0.001 mm³.

| part | window | hand |
| --- | --- | --- |
| p01 Row 3 mm ×3 | 3 of 3, 63029.637 | 3 of 3, 63029.637 |
| p02 Row 1.5 mm ×4 | 4 of 4, 63049.324 | 63049.324 |
| p03 Linear 3 ×3 of Row | 4 of 6, 62979.089 (0 and 3 named) | 62979.089, 0 and 3 |
| p04 Mirror -9 of Row | 2 of 4, 63098.904 (0, 2) | 63098.904 |
| p05 Circular about (-9.5) | 2 of 4, 63117.378 (0, 1) | 63117.378 |
| p06 Mirror of Linear 11 ×3 | 8 of 12, 62795.615 (0, 2, 0, -2) | 62795.615 |
| p07 Linear 1 ×2 of Mirror | 4 of 8, 63077.799 (0, 2, 1, 3) | 63077.799 |
| p08 Circular of Linear | 6 of 8, about 62850 (0, 3) | 62850.208 |
| p09 Mirror of Circular | 7 of 8, about 62820 (0) | 62823.009 |
| p10 Linear of Linear | 5 of 8, 63055.252 (0, 2.5, 1.25) | 63055.252 |

The frozen `main` fails every one of p03, p06, p08 and p09 ("Row 5 and 2 other features
failed"), so this branch is what makes them right.

**The table `two_cuts.rs` (121 cells).**
- It is generated: OVER (6) × HOW (4) × REPEATS (5) = 120, plus the review's part.
- Nine cells build nothing, and each says why:
  - Row × wholly inside, and Row × a centre over the void (8);
  - Linear × wholly inside × past the edge (1).
- Each built cell builds a real document and asserts three things:
  - the count;
  - the built volume against an independent closed-form hand figure (lens and cap
    formulas), within the stated error (at least 0.001), × 1.05 on the Touching cells
    when the body is not exact;
  - the words, sentence for sentence.
- The review's cell asserts 10 of 12, the volume and both sentences.
- The table passed in the model crate run. **With the repair out** (in a private copy, the
  `section::removed_volume` call removed from `bindings.rs`, `logs/replay5/m1-run.log`),
  **17 of 121 cells fail**, the engineer's figure:
  - DrillAndPocket Sliver/Tenth × Row, Linear, Mirror and MirrorOfPattern (8);
  - TwoDrillsAndPocket Tenth × the same four (4);
  - TwoDrillsAndPocket WhollyInside × Linear, Circular, Mirror and MirrorOfPattern (4),
    on the volume;
  - the review's part (9 of 12 against 10 of 12).
  Every failing cell has a pocket wall beside it, which is the fault's own class.

## "The stated error … runs up to 4% short when two drills touch": neither a wrong number of this branch nor one the window shows

- **Where it is.** It is in the table's cells "OneDrill Touching Circular/Mirror" (the
  engineer's `table*.log`). The engine gives 63268.69130 ± 0.018011 against 63268.67259 by
  hand, which is 0.01871 off: the error bound is 3.9% short of the true miss.
- **What the person reads.** The window does not show the bound. It writes the value
  rounded to `shown_step(error)`, the smallest power of ten at least twice the error
  (N-088). For 0.018 that is 0.1, so the person would read about 63268.7, and the truth
  (63268.67) is within one step.
- **The same configuration on the window** (`tc-circ`, `tc-mir`: drills at -26, -14 and
  their images about -18, two touching pairs): "about 62949" and "about 62950", against
  62948.673 by hand. The touching rows above read "about 63874.3" and "about 63811".
- **Every digit written is true, and the frozen `main` writes the same figures** on the
  same parts. `digits.rs` and the facet bound are unchanged against `main`.
- **The shortfall is a looseness of `main`'s facet bound, not of this branch.** The one
  thing the branch adds is the table's 1.05 slack on those cells, which is disclosed. A
  4% shortfall could move a written figure past "one step" only by about 2% of a step,
  and only where 2 × error sits just under a power of ten. I found no part where it does
  (not searched for further).

## Findings 2 and 3 put back (private copy `reviewR/mutant/src`, its own target)

- **Both out:** `the_receipt_invariant_runs_while_a_save_is_in_progress` and
  `a_notice_follows_the_receipt_of_save_undo_and_redo` fail (2 of 5 `replies::tests`).
- **Finding 3 out alone** (`file_commands.rs`/`picks.rs` back to `status`): both fail. The
  invariant test also asserts that "Saving ..." stands.
- **Finding 2 out alone** (`&& self.s.file.is_none()` back): only its own test fails, with
  "the notice during Save was not checked".
- **One step to the side of 3, on the hidden window** (`side5.py`, twice each):
  - *Save while two builds wait* (spacing 21, then 22, then Save at once): the person
    reads "Saved …", then "Saved …. Row 5: 1 of 2 holes cut …". The title is clean, the
    fields read 22, and the file holds 22.
  - *Save then Undo at once* (built or not): the last thing read is "Undo edit to Row 5.
    Selected Row 5. Row 5: 1 of 2 holes cut …". The title shows `*`, the fields read 20
    and the file holds 21, which is right.

## The merge with Circular Pattern's axis

**X2's probes, replayed on this head.**
- *The axis is asked for.* The press reads "Circular Pattern of Hole 1: click a round face
  … or choose X, Y or Z". The bore clicked gives 6 of 6 cut, 42229.916. Y axis gives
  "3 of 6 holes cut", which is the bushing's own part.
- *Nested part.* Turned and square both give Pair 43324.698 and "Ring (6 of 6 cut)" at
  42229.916.
- *A straight edge as the axis.*
  - The edge clicked after the press gives 4392.305 (hand 4392.305), and the field reads
    "about Box 1 edge (front / left)".
  - Count 4 gives 4000. Undo of the count gives 4392.305. Undo of the pattern removes the
    row, and Redo puts it back at 4392.305.
  - Another part's edge is refused, and the command waits.
- *A coincident axis.* Hole 1's own rim is refused after the press and before it ("Hole 1
  turns about its own axis there: every copy would land on it"), and the command waits.

**`3f4ee3b1`, on the hidden window** (`cpwait.py`: Row 5's spacing edited to 21, then
Circular Pattern pressed at once).
- The order is: the waiting status first ("Waiting for the body of Row 5 before running
  the command", with only "Choose axis" showing), then X, Y and Z appear under the same
  status. When the body arrives, the prompt reads "Circular Pattern of Row 5: click a
  round face …".
- Answers:
  - Y axis builds "Circular Pattern 1 (6 of 12 cut)".
  - Escape gives "Circular Pattern cancelled".
  - Another tool (Linear Pattern) gives "Linear Pattern 1 (5 of 6 cut)". The status reads
    "Building Linear Pattern. Circular Pattern cancelled" in `side5b`'s two-commands run.
  - Undo gives "Undo edit to Row 5. Selected Row 5. Circular Pattern cancelled …" with
    spacing 20.
  - A tree click gives "Selected Block".
  - Save gives "Saved …".
- In every case the file on disk holds no Circular Pattern. Only Save wrote, with spacing
  21 and no pattern. Nothing half-made is saved.

**The 44 tracked Circular Pattern files** (`x2/files5.py`, this head and the frozen
`5cf94c13`).
- On this head all 44 equal the engineer's sweep at `3f4ee3b1` in every field: label,
  volume, status, axis and bytes. Every one saves to its own bytes, except
  `samples/flange.solid`, an old-format sample both builds rewrite the same way.
- On the frozen `main`, all 44 were opened and saved.
  - **Every file saves to the same bytes on both builds.**
  - 12 are identical in every field.
  - The other 32 differ in label or status only (hole counts), except six whose volume
    differs.
- The differences are this branch's own:
  - labels and statuses with counts;
  - `own-axis-360x4` reads "1 of 4 cut", where `main` says "Row 3 failed. makes nothing";
    the volume is the same, 63858.628;
  - `round-face-circular4` and its reopen copy are exact on this head at 27564.7 (hand
    27564.698), and give no exact answer on `main` within 900 s.
- The six volumes that differ:
  - `terrace-one-0-Circular-pattern` and `…-words-branch` read 47796.602 on this head,
    my hand figure from an earlier read. `main` reads 47721.204: it cuts a copy that
    begins inside the part, a wrong part that `main` has and this branch repairs.
  - `round-face-circular4` (two files) is exact on this head at 27564.7 (hand
    27564.698); `main` stays at "about".
  - `roundseat-cbore-circ4` and `roundseat-csink-circ4` are exact on this head at
    27698.2 and 27861. `main` shows "about 27700" and "about 27900". I have no hand
    figure for these two (not worked).
  - `terrace-face-0` is 47796.602 on both builds; `main` says "Copies failed. makes
    nothing" where the head says "1 of 2 cut".

**The demos.**
- *v0.7 and v0.11*: `press "Y axis"` became a retry until the Y axis button is there.
  That is a fair wait, since a person also waits for the question.
- *v0.11*: the status is now asserted whole, with "3 of 3 holes cut" (tighter). The row
  tree expects "(4 of 4 cut)". Selecting the moved row accepts either label while it
  rebuilds, then asserts "(5 of 5 cut)" in the tree. Fair.
- *v0.20*: it waits for "Circular Pattern 1 (6 of 6 cut)" and then expects "6 of 6 holes
  cut". The volume and bore checks are unchanged. Fair.
- *v0.26*: `selected()` accepts the label with or without its count, and the volume
  check is unchanged. That is slightly loose on the label, but not an expectation moved
  to fit.

## The merge with the fillet

- **Files, opened, settled and saved on both builds** (`sweepu.py`, `sweepu2.py`): U's
  `designer-resized-branch` (v44), `rf-bracket`, `rf-enclosure`, `rf-flange`,
  `rf-lever-built`, `rf-lever-firstround`, `rf-lever-v44`, `hair-across-1e-7`,
  `hair-along-1e-7`, and W's `mirror-fillet` and `pattern-fillet` (a Fillet inside a
  Mirror and a pattern).
  - Once settled, every one has the same bytes on both builds, the same version (44 stays
    44, 41 stays 41, and no file is upgraded by a Save without an edit), the same refusal
    words and the same volumes.
  - The only differences are the hole-count labels on `rf-enclosure` and `rf-flange`.
  - My first pass caught rows still "(checking)". I re-read them after they settled, and
    they are identical.
- **A failed Fillet inside a Mirror or a pattern** (my parts, radius 15): the same row
  labels, words ("The triangle model could not verify the 15 mm fillet.") and volume
  (6283.185) on both builds.
- **`finish.rs`.** `root_clearance` went with its caller in `fillet2`. `line_hits` and
  `axis_start` were moved to `hole_copies` by this branch. None is called, and none had
  a test of its own that is now gone.
- **`mesh_engine.rs`.** Both conditions are kept on one line (`hole_counts` and
  `finish_error`).
- **`nested_body_recipe`.** It requests names for Fillet and Chamfer, as `d29cc92a` did in
  `combine.rs`. `main` has no test of that either (U: "not exercised").
- **`6f960fdb`.** It is no looser than the sentences `fillet2` writes, except for the
  kernel status (finding 4).

## No loss of work and no wrong number (step 6)

My 13 reopen-and-save parts (`replay6.py`) all reopen to the same bytes, at the same
figures as in earlier reads:
- three-deep 63396.814, through-stepped 71497.345, round-face-circular4 27564.7,
  three-points-one-off 22994.69, cbore-overlap-5 17768.487, seat-over-fillet 17813.252
  and multi-3-14 22743.363, each equal to its hand figure;
- partial-author 22277.788, and the roundseat parts 27698.2, 27986.27 and 27861;
- the close bores 0.0001 mm apart, left out by name ("closer than two bores can be told
  apart").

## The runs (once each, one at a time, all on `66fa1411`)

- Engine: 444 passed, 0 failed (18:54–19:02).
- The model's whole crate: 753 passed, 0 failed, 4 ignored, over 70 result lines
  (19:02–19:45, 43 min; `two_cuts` passed).
- The app's whole crate, with `SOLID_COUNT_STATUSES=1`: 926 passed, 0 failed, 4 ignored.
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded".
- `tools/gate/demos.sh`: "34 passed, 0 did not".

The runs had started before the move to `ff15c1f4`, so none was made there.

## The delta to ff15c1f4 (read only, not built or run)

- `git diff 66fa1411 ff15c1f4 -- app crates` touches only `fillet2`'s follow-up files
  (`finish_refusal.rs`, `lever_fillet.rs` with `words.rs` and the hair file) and
  `body_timing.rs`.
- **The table's new acceptance is no wider than the follow-up's own sentences.** The four
  forms it accepts are exactly the four the follow-up's `refusal()` writes: the width
  sentence ("A {size} mm {tool} needs" / "Two … need"), "The exact kernel reports that
  …", "The exact kernel could not make this {size} mm {tool}." and "The triangle model
  could not verify the {size} mm {tool}." Each is held to its own tool and size, and any
  sentence carrying "Error:", "::", "status <digit>" or a word with "_" is now rejected.
- **The new test** feeds the predicate four good and six bad sentences: a corner error,
  a status number, two type names, the wrong tool and size, and the old mesh sentence.
  It would catch a wrong sentence of those kinds, but it tests the predicate rather than
  a mutated writer.
- The width figure is still unchecked (finding 4).

## Probes not run, and why

- The four tests run directly on `ff15c1f4` (the runs had started on `66fa1411`, as
  allowed).
- Hand figures for `roundseat-cbore-circ4` and `roundseat-csink-circ4` (not worked; exact on the head and "about" on `main`, consistent with each other).
- A part where the facet bound's 4% shortfall moves a written figure by more than a step
  (none found; not searched further).
- A demonstrated wrong "nothing" through the Boolean fallback (finding 3): none found.
- A Hole from another plane meeting an earlier row's cut: only turned copies were tried.
- Put-backs of `3f4ee3b1` and `6f960fdb`: not run, since neither is a repair with a test
  of its own. I checked the behaviour on the window and the predicate by replica.
