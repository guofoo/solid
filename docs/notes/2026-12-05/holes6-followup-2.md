# holes6, after the replay: the sentences, one test, and the merge with `main`

To the engineer of `holes6`, on the same branch (`.worktrees/v017`, head `606b71a8`).
The replay is /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-replay.md
(reviewer R, a Claude engineer, 90 minutes; read it whole). Its parts, probes and logs
are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewR/ (`replay/`,
`replay6/`, `probes/`, `logs/replay/`).

## What stands

No loss of work, and no part, number or count wrong on the branch that `main` has
right. R0 is gone: 27698.2, 27986.27 and 27861 in the window, the saved file and STEP,
against 27698.200, 27986.267 and 27861.359 by hand. Every seat that is not whole is
left out; every copy that meets the part as its seed does is built to its hand figure.
Of 52 close-bore cells at and above 1.6e-4 mm the branch is right and exact in all 52,
where `main` has six wrong and said as exact. Each of nine faults put back fails
something, and the table lists every failing cell. That is the work, and it is good.

What is left is words and one test, and then the merge. A copy that is rightly left out
is told a reason that is not true of it. "It tells the truth" is a quarter of this
product's grade and a designer acts on the reason: these are repaired before the merge,
and the reviewer reads only what changed.

## The rulings

**1. A reason is made from what was measured** (F1). `round_seat::support`
(`crates/engine/src/exact/drill/round_seat.rs:217`) answers `DifferentEntry` for any
copy whose line does not cross the round face within 1e-8 of its point, and
`bindings.rs:1140` skips the "begins inside" test for a moved copy with a round seat,
so one sentence ("meets the round face off the line the seed sits on") is said of
copies that are ON the seed's own line: 1 mm into the shaft, 1 mm above it, mirrored
in the plane x = 1 (where `main` says truly "begins inside the part, under the wall of
Shaft along its axis"), turned 180 degrees about an axis 1e-3 or 1e-6 off.
- The reason says which thing was measured and, where a length was measured, the
  length: the copy begins inside the part (by how much); it begins above the face (by
  how much); it meets the face off the seed's line (by how much: a designer whose axis
  is 0.000001 mm from the shaft's can then see why three of four counterbores are
  missing); it meets the face on the seed's line at another radius (the cone's case,
  which the reviewer marks doubtful: say what is true of it).
- One function gives the sentence from the measurement, and the table asserts the
  words of every left-out round-seat cell, with cells for: along the seed's own axis
  in and out, Mirror in a plane beside the axis, Circular about an axis 1e-3, 1e-6 and
  1e-9 off, the cone along its axis.

**2. A copy's name tells it from its seed** (F2). "The copy turned 0° is 0.000100000
mm from copy 1": the copy is turned 0.0000573 degrees. Where the written angle would
read as the seed's own (0 or a whole turn), the copy is named by its number ("Copy
2"), as a Linear Pattern's is. One function names a copy; the angle is written by the
window's number writer.

**3. Advice names a repair that exists where the fault is** (F3: review R's R5, still
there inside a pattern). "At copy 1, the hole at point 3 lands off the part and removes
nothing: check the pattern's spacing, count or plane": at copy 1 nothing of the pattern
moves that point. At the seed's own position the advice is the Hole's ("move the
sketch point onto the part"); at a moved copy it is the pattern's. A table cell holds
it (the reviewer notes that none does: R5's cells are the Hole alone).

**4. Every left-out reason ends the same way** (F4): "... its ring crosses the edge of
that face: it is left out".

**5. No test checks less than it did** (F5).
- `the_volume_bound_and_measure_include_the_counterbore_and_the_conical_seat`: the
  close cells assert the volume of what was built against the closed form again (one
  bore where one is built).
- The sub-tables that moved into `Table` assert again that the generator built the
  whole product (`count == LIST.len() * ...`), in `Table::finish` or beside it: a list
  that loses a member fails.

**Not yours:** F6 (a demo fails when `quit` returns 2 after the app has quit cleanly)
is on `main` and goes to another engineer. The constant `BORE_SEPARATION_MM` stays at
1.5e-4 in this branch: it comes down to the kernel's new figure in a branch of its
own, after the kernel's repair has merged.

## The merge with `main`

`main` takes the large `picks` change (how every tool holds its picks:
`app/src/visit/`, `app/src/selection/`, `app/src/tree_menu/operation.rs`, and changes
in `app/src/combine.rs` and `app/src/patterns.rs`, which you also changed). Do the five
rulings first, then `git merge main`. It must be the `main` that holds `picks`: check
with `git merge-base --is-ancestor 440c47eb main` (status 0). If it does not yet, say
so in the hand-back and merge what there is: the architect's merged-tree check of
`picks` was still running when this was written.
- Read `app/src/visit/` before you resolve a conflict in the app: one function says how
  a visit ends and what it says, and guards fail if the selection is written from a
  tool's picks.
- No side's test is dropped (N-069). Every conflict of substance is listed in the
  hand-back: the file, what each side wanted, what you kept.

## Runs, once, at the end, after the merge

Build every target (`cargo test --release --offline --no-run`); the engine's tests;
the model's `hole_copies`, `patterns`, `holes_from_planes`, `review_h_grid` and
`sketch_holes`; the app's whole test crate; `tools/gate/volumes.sh`;
`tools/gate/demos.sh` on every demo. The machine is shared by five workers:
`CARGO_BUILD_JOBS=6`. All the rules of your brief stand (the hidden window only, `quit`
and never kill, nothing under `vendor/`, no installs, no network).

About an hour and a half.

## What to hand back

At most 250 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `606b71a8`; each of the five rulings in a line, with the cells added and
how many fail with the repair taken out; every sentence that changed, old and new;
whether `main` held `picks` when you merged, and each conflict of substance; the runs
with counts; what is left.
