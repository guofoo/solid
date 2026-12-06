# exact2, second round: what review Z holds it on

To the engineer of `exact2`. Review Z (read-only, a reviewer who wrote none of it) is
not clean: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-z-exact2.md
(its tools and pictures beside it in `review-z-work/`; its whole work folder, while
the scratchpad lasts, /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/ ).
Read it whole. Most of it confirms the work: 676 of 676 old files change in nothing
but numbers (largest 1.98e-7 mm), `main` reads every file the branch saves, the lever
holds in 20 of 20 cells within 6.8e-4 mm3 where `main` loses Sketch 3 in 8, the knob
and the flange now match their hand figures. Two things hold the merge and two rulings
are not held by a test. Same branch, same worktree (`.worktrees/v015`), head
`8899bf6a`.

## Rulings for this round

**A. Opening a file never marks it changed and never says it was adjusted, unless a
stored number had to move by more than the absolute tolerance** (finding 1). The
reviewer's version-7 file (a coincident pair stored 1e-9 mm apart; made by
`rz_legacy.rs` in its tools) opens on the branch as changed, with "Profile was
adjusted to meet its dimensions. It moved by at most 0.000001 mm"; `main` opens it
clean and says nothing. The cause it names: `solve_stored`'s legacy branch
(`crates/model/src/file/sketch.rs`, version < 8, `solve_legacy_angles`) never sets
`repaired` to false. Repair it, and hold the rule over the class and not the case: a
table over every sketch version the reader takes (the list is the reader's own: every
version constant it branches on) × what the stored sketch is (at the floor already;
off by 1e-9, inside the tolerance; off by 1e-3, outside it) × one relation kind of
each family the legacy paths treat apart (a coincident pair, an angle, a typed
length): opened, is the document changed, what is said, what a save writes, and what
the frozen `main` does with the same file (inside the tolerance the two agree: clean,
silent). The "moved by at most 0.000001 mm" sentence is itself a sign: a movement
that rounds to the tolerance is not a movement a person is told about.

**B. A refusal names relations that cannot all hold together, and none that can be
left out of that** (finding 2). The channel's 12- row now reads "Conflicts with Angle
1 = 0°, Angle 5 = 162°, Length 7 = 3 mm, Parallel: Line 5, Line 1", and Length 7
takes no part: the two angles and the Parallel are the whole conflict. The reviewer
is right that the cause is `main`'s: the list is whatever rows are left unsatisfied
at a least-squares compromise, so it depends on the seed; on `main` the 12+ row
named Angles 2, 6 and 8 falsely and the branch happens to cure that one.
1. **First the count**, on `main`'s build and on the branch, over every refused row
   of `crates/model/tests/fixtures/fully-fixed-edits.tsv` and of any other table
   that records a refusal's list: how many name a set that is not a conflict on its
   own (solved alone with the sketch's fixed holds, it can be met) or that is not
   minimal (one of the named can be left out and the rest still cannot be met). Two
   numbers each. Send them to "main" by SendMessage as soon as you have them: if the
   branch has no more than `main`, finding 2 does not hold the merge by itself.
2. **Then the repair, in the adapter, where the list is made**: the rows left
   unsatisfied are the candidates; from them, with the fixed holds and the edit that
   was refused, leave out each one in turn and keep it only if the rest can then be
   met (a deletion filter over a handful of rows, each a small solve of those rows
   alone: counted in solves, bounded by the list's length, run only when an edit is
   refused, never on the UI thread). If the candidates alone can all be met (the
   conflict needs rows outside the list), the list stays as it is today. The table:
   every refused row of the fixtures, the named set cannot be met and every
   one-left-out can. Every sentence that changes is listed, old and new, and each
   new one is true by that test.
   If this cannot be had in the time, hand back with the count and the reason; it is
   then a piece of its own.

**C. Ruling 2 is held by a test that fails with it out** (finding 3: taken out, 0
tests fail). A table from lists: what the two fixed things are (the origin, a Fix, a
held reference from the part, two references) × how far apart (0, 1e-10, 9e-7,
1.1e-6 mm) × which is the sketch's own: the point tied to both takes the winner's
numbers to the bit; at 1.1e-6 it is the conflict it is on `main`, in `main`'s words.
And the lever's table: the cell tied to the origin and to the projected centre must
fail with ruling 2 out; if it does not, say why the lever does not need it.

**D. Ruling 1 is held by the corpus** (finding 4: `one_pose`'s corpus test passes
with ruling 1 out). The corpus test asserts what the brief said it would: of the
equalities a sketch's relations make (coincident points, equal circles, typed radii
and diameters), how many are stored as two numbers, by kind, with the 111 that are
still two listed by kind and reason; with ruling 1 out it fails.

**E. What was asked and not shown** (the reviewer could not check it): the pillows'
sharp edges, 76 to 74: the two edge lists before and after, which two edges closed
and why (a picture or the lists in your scratch folder, the path in the hand-back).

Not in this round: finding 5 (the saved lever stores Sketch 3 at x = 80 while it
builds at 100) is `main`'s and is a piece of its own.

## Runs, once, at the end, one at a time, in the foreground of your own turn

`git merge main` first (notes only, unless `holes6` has merged by then: it meets you
in `tools/gate/volumes.txt`, and then each line of that file is derived again and
listed). Build every target; the model's whole test crate with
`SOLID_SKETCH_COMPARE=1`; the engine's tests; the app's whole test crate (if
`the_designers_bracket_chamfer_too_large_names_only_the_chamfer` fails, say so and
run it alone 30 times: it is a test on the clock that `main` has, 30 of 30 alone
there); `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo.

About an hour and a half. A and C first.

## Rules

As in your first brief, all of them: your worktree and scratch folder only, nothing
under `vendor/`, nothing under `docs/notes/` edited, no push, no history rewritten;
the platform is read-only (the filter of ruling B is in our adapter, by more calls to
the platform's solver, not by a change to it); a repair is done when its test fails
with the repair taken out; honest reporting.

## What to hand back

By SendMessage to "main", at most 300 words, leading with **"Can this be merged:
Yes"** or **"No"**: the head and the commits; A: the cause, the table's cells, what
fails with the repair out; B: the two counts, the filter or the reason it is not
there, every sentence that changed; C and D: the cells and what fails with rulings 2
and 1 out; E: the two edges; the runs with counts; what is left.
