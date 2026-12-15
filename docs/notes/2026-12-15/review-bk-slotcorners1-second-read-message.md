# Review BK, second read of slotcorners1 (message to the same Opus reviewer), 2026-12-15

Round 2 is in, by the same Codex engineer, on your three findings. The ruling it answers
is decision **N-371** in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` (law 1: what
follows keeps its side; law 2: nothing reached before is refused; law 3: a typed Corners
that would drop or change a recipe is refused on a copy as on its seed; the cut if a
wrong shape is found again). The hand-back is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/slotcorners1-round2-handback-codex.md`,
with `slotcorners1-round2-evidence/` beside it (the grid's tables, the four cuts with
their failing cells, the byte comparison against `main`). Read all three first.

## Where you read

    /Users/edwardtan/git/solid-new/.worktrees/new/reviewP     branch `slotcorners1`, head `418d5a19`

The same place as your first read. On top of `c17c9d3d`: `fa77392d` (the engineer's
merge of `main` with `barfit4`, the status bar's words), `dcece453` and `5809ebcd` (the
table, red), `ef76fd52` (the three laws and the changelog), `418d5a19` (the same sides
driven by a tangent circle's Diameter). The change is in the model alone
(`crates/model/src/document/sketch.rs`, `sketch/fields.rs`, the new
`sketch/fields/pose.rs`) and in the app's tests; nothing under `vendor/` or the engine.
You commit nothing and leave `git status --short` empty; every cargo command with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline.

## What this read is for: narrow

**1. Your three findings, replayed by your own steps** on hidden windows of this build,
each against a hand dimension as before: the four Offset cases of finding 1 (the
engineer gives seed (40,10)-(80,30) and copy (35,5)-(85,35) for the 30 mm move, seed X
16 to 44 for the copy narrowed to 38, (15,15)-(45,25) for the copy typed onto the seed,
and a refusal naming the Offset for the 8 mm narrowing); the slanted slot, the
equilateral triangle and the Ring of three of finding 2 (the engineer: the first two
write `main`'s bytes again; the 120-degree copy of the Ring still refuses on both
builds and is listed); the fifth corner on a Row copy and the two refusals that named
the wrong constraints, of finding 3.

**2. Each law taken out alone**, failing on content: the side comparison (the engineer:
152 cells), the former solve first (2: the slot and the triangle), the recipe check (4),
the Corners hold (90, your 17 among them).

**3. The match, arm by arm** (`Pose::branch` in `sketch/fields/pose.rs`; the hand-back's
table says what each arm tests or why it has no side). It is the heart of law 1: one
function over the engine's closed `Constraint` list with no default arm. For each arm
that answers "one pose only" or "a continuous family", try to make two poses that
satisfy the relation and differ by a side a person would see (a Length on a line whose
direction nothing holds; an Equal pair; a Symmetric pair about a line that itself
moves; a Midpoint; HorizontalPoints with the points passing each other; a Distance of
two points; a DistanceToRound from a point). An arm that is wrong is a finding only if
you can show a typed edit that lands the wrong shape through it.

**4. One step to the side.**
- *The special case:* the engineer says a free Offset partner at exactly twice the gap
  can land at its own coordinates on the wrong side, and is caught by the tool's ordered
  pair. Type edits at that figure, a little under and a little over it, from the seed
  and from the copy, and with the Offset inward.
- *The predictor:* a wrong branch gets small trial steps (1/16, 1/256, 1/4096) and is
  then solved whole; it "cannot establish that every possible solution has been found".
  So a refusal can be an excess one. Look for an edit `main` reached rightly that this
  build refuses (law 2), beyond the 702 cells: long moves across a narrow gap, an
  Offset of an Offset, an Offset with a Sketch Fillet on it, a copy that is itself a
  seed of a Row.
- *Routes the check must see:* a size typed in the sketch bar's Size field for a
  selected outline; Properties' Width, Height, Centre, Diameter, Corners, a point's U
  and V; a field routed to a driving dimension; **the Dimension panel's Value** for a
  Length or Diameter that an Offset partner follows. Is each inside
  `edit_sketch_checked`'s follower check, and if one is not, does `main` do the same
  there (then it is listed, N-322)?
- *What the check must not touch:* the engineer leaves a pointer drag outside it. Say
  what a drag does to an Offset partner on this build and on `main`'s code as you can
  tell from the sources; it is listed, not held.
- *Refusals:* is every refused file byte-equal to the file before, with no Undo step;
  does every refusal's sentence name a relation that is truly the obstacle (your
  finding 3's second half)?
- *The merge:* a typed size's receipt on the status bar through `barfit4`'s closing and
  its marks: is any receipt of this branch cut, doubled or lost?

**5. Runs**, as tasks you can stop: the build; the grid
(`cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields`);
the model's twelve sketch targets and its sketch unit tests (the commands are in the
hand-back's table); the guards that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
**Not asked for, and list them under what you did not run:** the model's and the app's
whole crates, the volumes and the demos (the engineer ran all four at this head, which
holds `main`'s code as it stands: 892 and 1,390 passed, none failed, 39 volumes, 34
demos), and the engine (no file of it changed; check that it is so).

## The report

Your last message is the report (write `report2.md` in your folder as well if you can).
**Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which class:
a wrong shape accepted (N-371's cut then applies: the hold stays only for proven
cells), something reached on `main` now refused, a recipe or constraint lost, the merge
with `main`, or another (decision N-284). A review judges its branch (N-322). Then: each
replay with the figures you read and the hand dimension; each cut's failing cells; the
arms as you read them; each step to the side with the exact steps and what the window
and the file showed; each run's command, passed, failed, ignored, seconds; **every probe
you did not run**; the tree clean, every hidden window you started ended with `quit`
and seen gone, nothing of yours running. The rules of your first brief hold, with the
last rule of `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: read a
value from the window whole with the node's `json=1` form.
