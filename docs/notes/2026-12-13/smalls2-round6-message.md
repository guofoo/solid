# `smalls2`, round 6 (small): the architect's message to the same Opus engineer, 2026-12-13

Round 6 of `smalls2`, small, on top of `f7f8bcae`: review AS's fourth look is **clean by N-101**
(`docs/notes/2026-12-13/review-as-smalls2-fourth-look.md` on `main`; decision N-306). Two things
before I merge: one expectation of yours that the window does not say, and the merge of `main`,
which has taken Sketch on Face since you last merged it and now conflicts with you in one line
of code. It is from the architect, not from the owner.

## 1. The expectation the window does not say

Your round 5 changed `edge_edit/tests.rs` (about line 904) to expect, for Edges refused on a
Fillet whose Intersect did not build: "... Escape keeps Fillet 1 as it was. Nothing of Part 1
is shown", and the changelog says so (lines 111 and 112 of your piece). The reviewer made that
state on a window (Box 1 intersected with Cylinder 1 moved 1000 mm away, its waiting Fillet
selected, Edges): the view is empty and the refusal ends **"1 feature waits for Intersect 1"**,
once, at 900 and at 2400. "Nothing of Part 1 is shown" comes only where the Fillet is not in
`failures`, which is the test's state and not the window's: the test installs the history and
leaves the Fillet out. With the Fillet recorded as the window records it, the reviewer's
private copy gave the window's words and failed your expectation.

- Make the test's state the window's (the Fillet's waiting recorded as the window records it,
  by the window's own road if there is one, not by a second hand-made insert), and expect what
  the window says, whole.
- Correct the changelog's sentence to it.
- Show that the corrected cell fails with round 5's change out (with round 4's `says_failure`
  back the part's sentence is gone).

## 2. Merge `main` (it conflicts; the other side described)

`git merge main`. Two conflicts, both small. I made a trial merge to see them; it is the
detached commit `9f7e1826` in `.worktrees/v019` (not on `main`, not to be built in or changed),
and your result should differ from it only by point 1:
`git diff 9f7e1826 HEAD -- . ':!docs'`.

- **`app/src/commands.rs`, about line 170.** `main` (branch `facefirst1`, decisions N-290 and
  N-292) made Sketch on Face a feature picker: pressed with nothing it can use, the tool is
  in hand and its cue is on the bar; pressed with a flat face or a plane already selected, the
  sketch starts at once and no tool is in hand. So it widened the condition under which a
  tool's words stand as the receipt of the revision:
  `picking::FeaturePicker::from_command(command).is_some() && (!matches!(command, Command::Finish(Finish::SketchOnFace)) || self.s.picking_sketch_support())`.
  You changed the next line to read what was said whole, `self.status_text()`, in place of the
  label's text. Both are wanted: `main`'s condition, your `status_text()`.
- **`CHANGELOG.md`.** Under `## v0.34.5 (in work, untagged)`: `main`'s piece on Sketch on Face
  first, under a heading line of its own,
  `**Sketch on Face takes the face or plane clicked after its press** (decisions N-290, N-292, N-300, branch `facefirst1`)`,
  with its table of commands and its paragraph "Found by its review and not repaired"; then
  your piece as it is. `## v0.34.4`'s entry and everything below it byte for byte as `main` has
  them.
- **What else `main` brought that meets your work**, with no conflict for git to show:
  - `view_answer` (`app/src/inspect_view.rs`): after a view command's words (Front, Fit, a
    display mode) the tool's cue is said again, through `self.status(...)`.
  - A new cue on the bar: "Click a flat face or a plane to start a sketch on it." and a
    refusal "To sketch on a face, pick a flat face of a part of its own".
  - `app/src/commands/picking/tests/face_first.rs` (855 cells) reads the status by a helper
    of its own, `words()`, from the label's text. With your bar the label holds the fitted
    text. In a test with no window that is the whole text; say whether any cell reads a text
    your fit would cut, and if one does, give the helper `status_text()`.

## 3. Runs (four threads, one at a time, each waited for)

`edge_edit::`, the health's and the notices' tests, `bar_fit`, `commands::picking::` (its
table), `finish::`, `visit::`, `inspect_view` by narrow filters; then by `tools/gate/demos.sh`
the 13 demos that read the status and `demos/v0.12.sh demos/v0.21.sh demos/v0.32.sh` (they
press Sketch on Face). One hidden window at 640 by 700 with Sketch on Face pressed and nothing
selected: the bar's words and the hint, a frame, and the same after Front. **Not the app's
whole crate**: you ran it at `f7f8bcae` (1,301 passed) and I run the whole suite on the tree
of v0.34.5.

## Hand back

The head; point 1 (the state, the words, the rule-out); the merge (each conflict as resolved,
the `git diff 9f7e1826 HEAD` outside docs); what you found for `words()`; the window's lines
at 640; the runs with counts and seconds; what you did not run. Review AS then reads the
difference, and I merge.

Rules as in every round: four threads, runs as tasks you can stop and never detached, hidden
windows only with private folders and quit by the remote client, never the shell's `patch`,
nothing under `vendor/`, commits local on `smalls2`.
