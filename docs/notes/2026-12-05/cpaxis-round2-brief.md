# cpaxis, second round: a correction of the brief, the review's small findings, and the merge

To the engineer of `cpaxis`, on the same branch (`.worktrees/v018`, head `e26b9aa9`).
Review X is /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-x-cpaxis.md
(reviewer Q, a Claude engineer who reviewed `picks`; an hour and forty minutes; read it
whole). Its probes are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewX/ .

## What stands

**Clean**: no work lost, no wrong part or number, no pattern built about an axis nobody
gave by any route the reviewer could reach, no false sentence on the new routes. The
bushing waits and says so, the saved bytes are unchanged while it waits, the bore
clicked gives 42,229.916 against 42,229.9156. All 44 tracked files with a Circular
Pattern save the same bytes on both builds. The default about Y put back fails 112 of
180 cells. This is the repair of the worst finding of the designer's session, and it
holds.

It does not merge yet for two reasons that are not yours: an error in the brief, and
the order of merges.

## 1. The brief was wrong about a straight edge (the architect's error)

Ruling 2 said a straight edge has no axis and is refused. On `main` a straight edge IS
the axis of a Circular Pattern: the pattern turns about the edge's own line ("Pick a
straight edge or a cylindrical face for the pattern axis"), as a SolidWorks user
expects. The branch, as briefed, refuses it at the click, so a new pattern about a
straight edge can no longer be made (an older document that names one still builds).
- **A straight edge gives its own line as the axis**, picked with the seed or clicked
  while the command waits, and finishes the command at the click. A round face or a
  round edge gives its axis, as now. A flat face, a curved edge that is no circle or
  arc, empty space: refused in words that say what is needed, and the command waits.
- The words: "Circular Pattern of Hole 1: click a round face or a round edge to turn
  about its axis, a straight edge to turn about it, or choose X, Y or Z".
- Properties names what it turns about truly: "the axis of <round face or rim>" and
  "about <the edge's name>" for a straight edge (the review's F6: an older document
  about a straight edge now reads "the axis of Box 1 edge (back / top)").
- The table gains the straight edge as a way of giving the axis (picked with the seed;
  clicked after), on the four placings, with volumes against hand figures.

## 2. From the review, small, in this round

- **F1. An axis through the seed itself is refused at the click.** The seed's own rim
  or wall taken as the axis saves a row "Circular Pattern 1 (failed)" that can never
  make a copy (`main` refused the pick). Refused at the click with the reason ("Hole
  1 turns about its own axis there: every copy would land on it"), and the command
  goes on waiting. The class is any axis on which every copy lands on the seed, not
  this rim: the seed's wall, its rim, a face or an edge coaxial with it.
- **F3. The waiting stage is in the generated tables by construction.** It is there by
  one line written by hand in `stages()` (`app/src/visit/tests.rs:67`); taken out, the
  tables shrink (2,604 to 2,568 and 2,997 to 2,847) and no test fails. A stage that
  exists and is not in the list fails a test (the list made from the type, or a guard).
- **F5.** Two round things picked with the seed are answered in words about an axis
  ("Pick one round face or edge for the axis"), not "Pick one part to set the plane or
  direction", and the command waits.
- **F7.** A click at (650,350) on the bushing's rim selects the edge in Select and is
  taken for empty space while the pattern waits; at (690,395) on the same edge it
  builds. Find why (the reviewer's `give.py`), and say; a round edge that Select takes
  is taken by the wait.
- **The kinds of round thing the review could not try on the window**, as cells of
  your table: a cylinder's face, a cone's, a torus's, a fillet's face, a ball (which
  has no one axis: refused, in words), a whole rim, an arc that is not a whole circle,
  a rim on a slant and a spline edge (refused). Each that builds, against a hand
  figure.

Not this round (the words piece has them, with R1 of `picks`): F2 (Save and a click on
a tree row end the wait without "cancelled") and F4 (a second press says "cancelled"
while it waits again); both are the same on `main` for Mirror.

## 3. The merge: `holes6` goes first

`holes6` (repeated Holes; a Codex engineer; in its last rounds of review) merges before
you. It changes files you changed: `app/src/patterns.rs` (the source stage of a
pattern now asks for the seed's body through `app/src/patterns/source.rs`, and that is
being reworked once more so that one place answers for every command),
`app/src/refresh.rs`, `app/src/replies.rs`, `crates/engine/src/bindings.rs`.
- Do sections 1 and 2 first, then `git merge main`.
- If `holes6` is on `main` by then (`git merge-base --is-ancestor 1255dc7b main` is
  true), the conflict is yours to resolve with both sides in front of you: no side's
  test is dropped (N-069), and every conflict of substance is listed in the hand-back
  (the file, what each side wanted, what you kept).
- If it is not, say so in the hand-back. You will be asked to merge `main` once more
  when it is; do not merge the branch `holes6` itself.

## Runs, once, at the end

Build every target; the app's whole test crate, the model's and the engine's tests;
`tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo. All the rules of your
brief stand (the hidden window only, `quit` and never kill, nothing under `vendor/`, no
installs, no network; `CARGO_BUILD_JOBS=6`, the machine is shared by five workers).

About an hour and a half.

## What to hand back

At most 250 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `e26b9aa9`; the straight edge (the words, the cells, an older document's
bytes); F1, F3, F5, F7 in a line each, with what fails when each repair is taken out;
the kinds of round thing and their figures; whether `main` held `holes6` when you
merged, and each conflict of substance; every sentence and every expectation that
changed, old and new; the runs with counts; what is left.
