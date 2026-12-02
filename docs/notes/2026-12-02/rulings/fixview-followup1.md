Your eight repairs are on `main`, in the first fix release (v0.30.1): another engineer
merged the four fix branches on one branch and kept every test of yours. Measure's geometry
in the engine, the fields that know an area from a length, and the row that no longer jumps
were the three I most wanted. Thank you.

A second pair of reviews has come back, of the eight versions that landed after the ones
you repaired. One is in `DIR/review-d.md`: geometry, files and the window's workers, sixteen
findings. Six are in v0.26 "Holes and ribs", whose author is in the middle of another
repair. You have shown that you can repair geometry you did not write: they are yours.

## In your worktree

You are on a new branch `fixribs`, cut from `main` (which has v0.30.1 and everything
through v0.30 and v0.28). Read the v0.26 entry of `CHANGELOG.md` and decision N-070 first.

## The findings (the review's numbers)

**2. A wrong volume shown as exact.** A radial blind hole of 4, 7 deep, counterbored 8 by 3,
in a cylinder of radius 20 and length 40: 50,069.473 mm³ with the hole at 0° round the
axis and 50,068.541 at 23°; the true value is 50,069.4725 at any angle. The exact builder
takes the drill's entry from a triangle of the stock and builds the exact cutter from that
point (`crates/engine/src/exact/recipe.rs:572`, `crates/engine/src/finish.rs:132`). The Hole
command only offers flat faces; the file reader accepts a stored pick on a round one. What
must be true: an exact body never depends on a triangle. Either a hole on a round face is
built from the true surface, or it is refused as not exact, with its reason. Check every
kind of hole, and Simple holes too.

**3. A new Box placed inside a rib.** Beside a bracket turned 90° about Y that has a thick
rib on its end face, Add Box puts the box 1,260 mm³ inside the rib: the placement takes
only the rib's stock bounds (`crates/model/src/document.rs:681`, `:1181`). The first fix
release repaired the same for parts made on planes: find that repair and make this the same
rule, for every kind of feature that adds material outside its stock.

**5. A rib accepted across a gap.** A notch 0.8 mm wide cut in the wall under a 6 mm rib,
between the rib's middle and its end: the engine accepts a straight prism as exact, with a
gap along the contact; the check samples only at the middle and the two ends of the
thickness (`crates/engine/src/rib.rs:214`, `:227`). What must be true: an accepted rib
touches the part along its whole thickness; where the support changes across it, the rib
follows the part or is refused with its reason.

**12. A valid rib refused.** A chain of two lines through (11, 6), (15, 10), (20, 6) against
a flat wall at Y = 6: both ends on the same straight edge of the section, an 18 mm² triangle,
108 mm³ at 6 thick. Refused ("the ends do not bound a space") because both ends have the
same supporting edge, before the polygon is looked at (`crates/engine/src/rib.rs:96`).

**8. A rib that stops building when its sketch gets a converted edge.** A rib on a face
sketch builds at 57,420 mm³; Convert adds one construction edge to the sketch; the rib then
says "This feature has no such sketch section." The model gives Rib a section; the engine's
branch that resolves a sketch's references handles only Loft and Sweep
(`crates/model/src/document/rib.rs:56`, `crates/engine/src/bindings/sketch.rs:84`). Every
feature that takes a sketch takes a sketch with references.

**9. The rib's sloping face has no name.** Its caps name the rib; the slope does not, so a
sketch on it is a fixed sketch that does not follow, and an existing sketch cannot be put
on it (`crates/model/src/document.rs:626`, `crates/engine/src/exact/names.rs:111`). Every
face a rib makes has a name (N-042) that survives the bracket being resized.

## How to work

- As in your first brief: reproduce each with a failing test before you change anything;
  then the neighbours; one commit per finding. Volumes against formulas to three decimals.
- The reviewer notes, for you to say what it would take and not to do now: the app chooses
  a rib's stock, thickness and side before asking the model.
- A changelog entry at the top titled `## Fix release (number given at the merge)`.
- Before you hand back, on a release build: `demos/v0.26.sh` three times, every other
  `demos/*.sh` once, the whole suite; `CARGO_BUILD_JOBS=4`. About two hours; take them in
  the order above and say exactly which are done. Hand back **leading with "Can this be
  merged: Yes" or "No"**, in your last message and in `DIR/report-fixribs.md`. Name every
  shared file you change: the Shell's author is repairing the Shell in
  `crates/engine/src/exact/recipe.rs` and `shell.rs` at the same time.

The environment rules are the ones you were given. Commit on `fixribs` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixview
