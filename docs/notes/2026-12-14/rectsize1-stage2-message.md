# rectsize1, stage 2: the repair (to the engineer who measured it), 2026-12-14

Your measurement is the ground of decision N-352 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: read it. The loss of the holds was
not known before you found it. Now you build the repair. You commit on a branch of your
own; you do not merge.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v018   (make the branch `rectsize1` here, from `main`)
    report: the same `report.md` in your folder, a part headed "Stage 2"; files under `stage2/`

## Three laws, for every field of the class you listed (N-352)

1. **A typed value keeps what holds the sketch.** It never removes a relation, a
   dimension or a datum, and never replaces a point or a curve by another: a scalar edit
   keeps the ordered identities at any coordinate (the overlap you found in
   `LoopSeed::matches` and `set_outline`'s replacement path). Only Corners with another
   count or kind of corner changes a path.
2. **Reached, or nothing changes.** After the solve has settled, the field's own
   quantity is measured on the pose, and the outline must still be what it was (a
   rectangle still a rectangle, with its fields). If the value is the typed one (to the
   precision the field shows), the edit is committed as one step of Undo. If not, **the
   sketch stays as it was to the last bit**, and the bar says the value it stays at and
   what holds it: by name where the solver's answer or the relations on the outline's
   own points give one ("Width stays 40 mm: Point 1 is on the origin and Length 2 =
   40 mm hold it" is the shape; the words are yours), and plainly where they give none.
   No half step is ever written, and "Updated outline" is never said of a value that was
   not reached.
3. **A size reaches what is free.** Width, Height and Diameter are held at the typed
   value for that one solve, on the outline as it stands (you found
   `SketchGeometry::solve_relation_holding`): about the centre where the centre is free,
   otherwise from what is held, so that the rectangle drawn from the origin takes Width
   60 by moving its free side. The bar then says that the centre moved and what kept the
   other side. A Centre is a rigid move: reached or refused under law 2. Corners is taken
   as a whole tuple or not at all. A point's U and V keep their present road.

Nothing temporary is left behind: no relation, no datum, no label, no id used up. The
solve stays where it is run today (the UI thread does not gain a wait; an expensive one
goes the way the sketch's other solves go).

**Not faults, leave them:** the 22 cells that reach the value while something tied
follows (a size through its own Length, Equal partners). And `Field::Dimension` is the
control, not the class.

## Order

**First laws 1 and 2, committed and green; then law 3.** If law 3 is not done within the
round, stop and hand back laws 1 and 2 alone and say how far law 3 is: they are the
truth, and law 3 is the convenience.

## The table

Your grid is the table: the 184 cells, generated from the lists (the fields, the holds),
each on a real document, with the sort it must now have: reached alone; reached and the
centre's move said; refused, unchanged to the last bit, and said. **None silent, no hold
lost**: every cell compares the relations, dimensions and datums before and after. Three
things about how it is built:
- **It enters where the window's input enters** (a field's exit as the text input
  reports it, through `commit_fields`), not at the model's function: today another
  branch failed a second review because its table entered behind the place where the
  fault was (decision N-348).
- It asserts on what was built: the measure taken from the saved file's points, the
  relations' list, the bar's sentence; a second and a third typing of the same value.
- Expected figures are typed by hand from the cell's geometry (60, 30 and the corner at
  the origin), never read back from the code under test.

The fourteen overlap cells and the by-hand part (Width 60 on the 40 by 20 rectangle from
the origin: 60, the corner at the origin, the centre at 30 and said) are named cells.
Put-backs, each alone, failing on content: law 1 out (the fourteen lose their holds
again), law 2 out (the half steps are written: 50, 55, 57.5), law 3 out (the held
rectangle refuses instead of reaching 60).

## Beside other work

`editwait1` (not merged, in its third round) changes the top of `commit_fields`
(`app/src/commands.rs`) and `FieldExit::finish_displayed`, which wraps a field's edit in
`edit_on_part` against the displayed pose: keep that wrap as it is on `main` and change
what the edit does underneath it, so that the two meet in few lines.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; count and seconds; long ones as tasks you can stop)

- The new table; `cargo test --release --offline -p solid -- fields:: dimensions:: sketch_tools::`
  and the modules of every file you touch; the model's tests of `document/sketch`
  (`loops`, the outline's edits); the engine's whole crate if you touch the engine.
- The guards that read the sources (the house rules give the command).
- **The model's whole crate and the app's whole crate, once each on your final head**,
  one after the other (about an hour and a half and three hours beside other work;
  decision N-342): `cargo test --release --offline -p solid-model --no-fail-fast`, then
  `-p solid`.
- `tools/gate/volumes.sh`; `tools/gate/demos.sh`, all of it, as it stands.
- On hidden windows of the release build: the by-hand part, the two losses as you
  reproduced them (`loss.py`), a circle with a held rim point, one refused Centre: what
  the bar says, the saved file, one Undo.

## The changelog

A piece at the top of the newest entry (I move it under the next version at the merge):
what a designer sees now when a size is typed, in two or three examples with their
numbers; what is refused and what the bar says; under "Still open" what you left.

## The hand-back

`report.md`, the part "Stage 2", and its substance as your last message in at most 400
words: the head and the commits (laws 1 and 2 apart from law 3); the one function the
class now passes through, or why there are several; the table's counts by sort before
and after; the put-backs with their figures; the windows; the runs; what you did not
run or build; the tree clean and nothing of yours running. The house rules bind you as
in stage 1.
