Command first across twenty commands, grids in one edit, Mid Plane and the gap between two
edges, in two hours: thank you. Most of it is what was asked. One thing I must send back
because it makes a habit worse than it was, and then there is the merge round.

## 1. Trim must trim at the click, as it did

`demos/v0.25.sh` lines 187 and 188 were:

    w.press('Trim'); w.point(20,0); w.expect('Trimmed the curve')
    w.point(16,0); w.expect('1 closed outline, area')

and are now:

    w.press('Trim'); w.point(20,0); w.rc('key','c=ReturnKey','wait=1'); w.expect('Trimmed the curve')
    w.press('Trim'); w.point(16,0); w.rc('key','c=ReturnKey','wait=1'); w.expect('1 closed outline, area')

Before your change Trim was already command first, and better than staged: press Trim once,
and every click trims a piece at once, with the tool staying for the next click. That is
how a SolidWorks user trims. Now each piece needs a click, a Return, and Trim pressed
again. The script was changed to fit, which the rules for demo scripts do not allow: a
script must still check what it checked before, and here it checked that a person trims
with one click. Put those two lines back exactly as they were, and make them pass.

The rule that this case shows, for every command you touched:

- **A command applies as soon as it has what it needs, and stays active for the next.**
  Where one pick completes the operation, the click does it at once and the tool remains:
  Trim (a piece), Sketch Fillet with its radius set (a corner), Convert (an edge), Offset
  (a chain, with its distance set), Horizontal and Vertical (a line), a feature Fillet or
  Chamfer with its size set is NOT one of these (a designer picks several edges for one
  feature: staged, then Return or Apply). Where a command needs a fixed number of picks, it
  applies when the last one is made and stays active for the next set: Parallel,
  Perpendicular, Equal, Tangent, Coincident, Midpoint (two picks each). Where the number of
  picks is open, they are staged and Return or Apply finishes: Sketch Mirror (entities,
  then the line picked last, or Apply), Sketch Row and Ring (seeds, then Apply), the
  feature commands.
- Escape, or pressing the command again, or choosing another tool, leaves the tool. Undo
  takes back one application at a time.
- The status always says what the next click will do.
- Go through your table of twenty with this rule and say for each which of the three it is.
  Any other place where a command that used to act at once now waits for Return is put
  back the same way.

## 2. Hole, command first

Your table says Hole is the one command that still refuses an empty selection. It is the
command a SolidWorks user presses first of all. Hole pressed with nothing selected becomes
a tool: the status says "Click a flat face to drill there, or pick a sketch with points";
a click on a flat face makes the hole at the click, as Hole with a face picked does today;
a click on a sketch with points, or its row, makes the hole at its points. The engineer of
v0.32 changed the Hole's code today (see below): make the smallest change that does this.

## 3. The file version

You took 34 because 32 and 33 were "reserved". v0.32 landed with **32** and nobody took 33.
Versions are given in landing order and none is left empty (decision N-056): yours is
**33**. A file of version 30 (a Hole at sketch points), 31 (your editable patterns) and 32
(a Hole drilled from the other side, a Hole Up to Next) must each open on your branch to
the same part: `files_of_version_30_and_31_open_to_the_same_parts` is there to extend.

## 4. The merge round

`git merge main` on `habits2`, then build every target, tests included
(`cargo test --release --offline --no-run`): today two branches that merged cleanly as text
did not compile together. What landed since you branched, so that you can resolve each
conflict with both sides' intent:

- **v0.32 "Holes where a designer puts them"** (tagged): a Hole from a point on a plane
  drills to the part; a Hole's Depth is a list (Blind, Through All, Up to Next) in
  `app/src/field_choices.rs`; From two edges takes any straight edge of the part
  (`app/src/finish/`); file version 32 in `crates/model/src/file.rs` and
  `tests/imported_step.rs`; `Solid::Holes` takes `seed: Option` and `ends`. In
  `app/src/dimensions.rs` Delete now removes a point and a line selected together.
- **Small true-ups**: a second press of Mirror, a pattern, Fillet, Chamfer, Shell or Hole
  **while that feature is being built** is ignored with "Mirror is still being built. Wait
  for it to finish, then press the next feature". That must hold together with your rule
  that pressing a command again leaves its tool: while a feature builds, the press says it
  is still being built; when nothing builds, it toggles the tool. A patterned copy is named
  as a copy in the status. The countersink table in `crates/model/src/hole.rs`.
- **The truth repairs**: a clicked dimension stores its value through
  `fields::without_noise`, and the Value field shows the stored value in full
  (`app/src/dimensions.rs`, `fields.rs`). Your gap between two edges is a reference
  dimension and stores nothing.
- **The changelog** has, from the top: `## v0.32`, `## v0.31.3`, `## v0.31.2`. Your bullets
  go under a new heading at the very top:
  `## v0.33 "Command first": press the command, then pick (2026-12-02)`, with what a person
  can now do, how, and the known problems.

No test of either side is deleted, weakened or ignored. If two cannot both be true, stop
and tell me which.

## The rules, and the checks

The rules are those of your brief. Then, on a release build of the merged branch:
`demos/v0.25.sh`, `demos/v0.30.sh`, `demos/v0.31.sh` and `demos/v0.32.sh` three times each;
every other `demos/*.sh` once (32 scripts now); `cargo test --release --offline --no-fail-fast`;
the model's tests once more with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on
the hidden window, with frames you look at: a keyhole trimmed with two clicks and no
Return; a rectangle's four corners rounded by pressing Sketch Fillet once and clicking
four times; Hole pressed first and a face clicked.

Hand back as your last message, and in `report-habits2-merge.md` in your report folder, at
most 300 words, leading with "Can this be merged: Yes" or "No": the table of commands with
which of the three kinds each is; the two lines of `demos/v0.25.sh` as they now stand;
Hole; the file version and how the three older versions open; how a second press behaves
while a feature builds and when nothing builds; the demo scripts changed, each with its
reason; the totals.
