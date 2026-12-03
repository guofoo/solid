Trim trims at the click again, Hole is a tool, and your table of which command applies at
each click, at each pair and at Return is exactly the rule I meant. Thank you, and you were
right to stop at "No": two branches cannot share a file version.

**Your file version is 34.** While you worked, another engineer's branch landed with 33
(`crates/model/tests/hole_side.rs`: a Hole from a point on a plane stores which side of the
part it drills from; a file of version 32 opens drilling from the sketch's facing side, as
before). Versions go in landing order (decision N-056): I told you 33 when it was free, and
it was taken before you came back. Grids and what else you store are 34. Files of versions
30, 31, 32 and 33 each open on your branch to the same part: extend your compatibility test
with a version-33 Hole from a plane.

Then the merge round, and nothing else new. `git merge main` on `habits2`, build every
target, tests included (`cargo test --release --offline --no-run`). What landed since the
commit you validated against (`390bc808`), so that you can resolve with both sides' intent:

- **Revolve asks for its axis** when the sketch has no centreline or several (decision
  N-088): it changes nothing, opens a list under Revolve and waits
  (`app/src/revolve_axis.rs`, `features.rs`, `field_choices.rs`, `commands.rs`,
  `tree_menu.rs`, `state.rs`). It is a wait of the same kind as your tools: pressed with
  nothing selected, Revolve should say what to pick as yours do, and with a sketch
  selected it asks for the axis as theirs does. Make the two read as one.
- **A Hole from a point on a plane drills from the plane's side** (file version 33;
  `app/src/finish/hole_points.rs`, the engine's and the model's `sketch_holes.rs`). Your
  Hole tool, a face clicked or a sketch with points picked, goes through the same code.
- **Delete says what was not deleted and why**; a sketch's label names its part; a Fit
  pressed before the part is shown is done when it arrives (`combine.rs`, `refresh.rs`).
- **A new feature makes its row at once** and is built in the background; a row whose exact
  build was given up says why and offers Rebuild on its menu (`app/src/features.rs`,
  `finish.rs`, `combine.rs`, `tree_menu.rs`, `patterns/tests.rs`; decision N-088). Your
  staged feature commands end in that path: a Fillet applied by Return makes its row at
  once.
- **Numbers are written to the digits their bound gives** (`crates/engine/src/digits.rs`).
- **Up to Next leaves into a bore whose far side is flat** (`crates/engine/src/extrusion_end/`).
- The table of volumes has 38 bodies. The changelog's top heading is now
  `## v0.32.1: the repairs for the fifth by-hand session (2026-12-02)`; yours,
  `## v0.33 "Command first": press the command, then pick (2026-12-02)`, goes above it.

No test of either side is deleted, weakened or ignored. If two cannot both be true, stop
and tell me which.

The rules are those of your brief. On a release build of the merged branch:
`demos/v0.25.sh`, `demos/v0.30.sh`, `demos/v0.31.sh` and `demos/v0.32.sh` three times each;
every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`; the model's
tests with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`. Write the demo script the
roadmap gives for v0.33 as `demos/v0.33.sh` (docs/ROADMAP.md, `### v0.33 "Command first"`),
in the style of `demos/v0.32.sh`, and run it five times in a row.

Hand back as your last message, and in `report-habits2-v34.md` in your report folder, at
most 200 words, leading with "Can this be merged: Yes" or "No": the file version and how
the four older versions open; how Revolve reads with nothing selected and with a sketch
selected; `demos/v0.33.sh` five of five; the totals.
