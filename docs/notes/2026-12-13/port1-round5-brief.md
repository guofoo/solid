# `port1`, round 5: a fresh engineer, briefed from review AQ's fourth read (decision N-314)

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. You take over a
branch you did not write. Read `AGENTS.md`, `docs/ARCHITECTURE.md` and, in
`docs/DECISIONS.md`, the rows N-245, N-280, N-304, N-310, N-311 and **N-314** (in the shared
checkout, /Users/edwardtan/git/solid-new: your worktree's copy is older).

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `port1r5`, cut from `ee908578`, the head of `port1`; its target folder is built at that head)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/port1r5/

**The rules of the house are in /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md .
Read that file first; every line binds you** (your worktree only; four threads:
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command; the app only hidden,
with `--remote`, a file path and private data and lock folders, stopped with `quit`; never
type `patch`; nothing under `vendor/`). Two things of your own: a worktree under
`.worktrees/new/` builds against the platform as the owner updated it and must stay there;
and the previous engineer's whole runs are still going in `.worktrees/new/port1`: do not
touch that worktree.

## What the port is, and the fault that keeps coming back

`port1` moves the tree to the platform as the owner updated it on 2026-12-10. The
promise: on the new platform the program does what v0.34.3 does on the old one. The new
solver stops at its tolerance, not at the last bit, so the port judges a sketch "at its
zero" (the solver's tolerance times the sketch's extent, about 1e-10 of its size). Where
that zero is allowed to judge has been ruled three times and been wrong three times:

- N-280 let it judge a build. Review AQ's third read: a whole part the tag builds (a tab
  with a side 5e-10 mm long, 500 mm3) had no body.
- N-304: a feature that is in the document is built by the tag's tests to the letter
  (`Judge::AsRead`); the zero stands at the door (a click, a typed side, a drag, a tie, a
  command's acceptance of a new feature). Round 4 built that and measured 2,064 bodies:
  none differs from the tag.
- **Review AQ's fourth read, not clean, a wrong part**
  (/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-aq-port1-fourth-read.md ,
  with `review-aq-4-evidence/`; read the report whole, it is the best account of this code
  there is). The same tab drawn on a Box's face from a projected corner, made and saved on
  the tag. On the port its sketch's row is marked failed at open, where the tag marks
  nothing. Widen the Box from 40 to 50: the body follows (the feature is built by the
  tag's tests), but the editor shows the sketch at its stored points, 5 mm from where the
  body stands. Release Reference on the projected centreline, Finish, Save: **the boss
  moves 5 mm**, the volume unchanged, nothing said. The cause as the reviewer traced it:
  the engine's draw route (`SketchPlaneUse::Draw`, `crates/engine/src/bindings/sketch.rs`,
  two places) resolves the sketch under its references and then asks
  `ReferenceSketch::profile`, which judges at the zero, and **throws the resolved pose away
  when the zero refuses it**. The previous inventory had listed that caller among the
  gestures ("the sketch on a face while it is drawn"). The reviewer's control
  (`review-aq-4-evidence/control.diff`: both places ask `built_profile`) gives the tag's
  points, the tag's row and the tag's released file.

## The rule, as it now stands (N-314)

**The zero refuses a gesture. It never changes what is shown, said, kept or written of
what a document already holds.** What a document holds is built by the tag's tests
(N-304), and it is *resolved, shown and marked* by the tag's tests too: the pose of a
sketch under its references, a row's state, its words. A gesture the zero refuses leaves
everything as it was and says why.

## Stage A: measured first

**A1. Every caller that judges at the zero, and what its refusal does.** From the code's
own list (every use of `Judge::AtZero`; every caller of `Outline::validate`, of
`ReferenceSketch::profile`, of `validate_loft_sections`, of `refused_at_zero_alone`,
`sketch_door` and `sketch_buildable`, of `overlap_reason` and `extrude_warning`;
`mesh_profile`; the solver's endpoint test where its `zero` is not 0), for each caller:
(i) the roads that reach it **with no gesture made on that sketch**: an open; a rebuild
after another feature's edit; the display of the sketch or of a later feature; Edit Sketch
entered and left with nothing done; Undo and Redo; Recover; Reload; (ii) what its refusal
does there: refuses a command and leaves everything as it was, or drops a pose, marks a
row, changes words, or changes what a later command writes. The previous list by kind is
in `port1-handback-opus-4.md` beside the review; do not trust its kinds, check each. Hold
it with a guard in the house's way (a test that reads the source): every such caller is
in the table with its class, and a caller added later fails the guard.

**A2. Rows and poses, not only bodies.** Round 4 compared bodies. (a) Over every sketch of
the body table's inputs that has references to a part: resolve it as the draw route does
and count those that `profile` refuses and `built_profile` takes. (b) On hidden windows of
the frozen v0.34.3 build (/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/)
and of your head, for the eight parts of `crates/model/tests/builds-as-tag/` and the parts
review AQ made on the tag (`review-aq-4-evidence/parts/old-make-*.solid.unchecked`; copy
them): at open, every row's label and the bar. Which differ.

**If A1 finds a caller, other than the draw route, whose refusal changes what is shown,
kept or written with no gesture made: stop and report it to me before you change it.** So
too if A2 (a) names a part of the corpus that was not made to test this.

## Stage B: the repair, ruled

**B1.** The draw route judges the resolved pose as the placement does (`built_profile`):
the pose the editor shows and edits is the pose the feature is built from.

**B2. One step to the side, measured and not repaired:** when even the tag's test refuses
the resolved pose (a tab that truly overlaps once the Box is widened), the pose is
dropped on the tag too. Does Release Reference then write the stored points there as
well (`app/src/part_sketch.rs` takes the display pose into `edit_on_part` and permits a
release without a valid projection; `crates/model/src/document/sketch/references.rs`
copies live points only when a pose is there)? On the tag's window and on your head. If
it does, it is an older fault than the port: say so with the steps, and I list it.

**B3. The table grows from "builds as the tag" to "follows as the tag".** Review AQ's
`ref`, `ref2` and `tied` and its two parts with a live projected side under the zero, as
fixtures made on the tag, each asserting: at open, the rows' states are the tag's (no
failed sketch); after the Box's width goes from 40 to 50, the resolved points are the
tag's (Point 3 at (-25, -10)) and the boss's top face runs from x = -25 to -10; after
Release Reference on the centreline and a save, the file is the tag's file
(`parts/old-rel-edge-*.unchecked`), byte for byte. And one cell in the app for the
editor's pose and the release. Each fails with B1 taken out. A part goes into a tests
folder that `every_tracked_part_round_trips` covers only if that test passes with it.

**B4. The record** (review AQ, section 7, and its findings against N-310's listing): 1,283
tracked parts, not 1,273; 387 of 394 product files equal at the first save; the message
at `crates/model/tests/sketch_file_roundtrip.rs:226`, which claims more than its test
checks; "with the sketch as read" said as what the tables support. Under "Still open",
the limit as it is and no wider: a new feature is refused only where the zero judges the
outline itself unbuildable (two sides on each other, fewer than three corners), a short
side alone does not refuse it; an edit that leaves a side under the zero is refused, one
that makes it ordinary is taken (the tab's Length 4 typed to 1); Release Reference on a
point of such a sketch is refused where the tag releases it.

## Runs (four threads, one heavy run at a time)

Narrow while you work. On your final head: the engine's whole crate; the model's whole
crate plain and again with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; the app's
`features::door_tests`, `close_tests`, `part_sketch` and every filter you touched. **Not**
the app's whole crate, its status modules or the demos: they run once, on the head that
holds `main` after three other branches are in it, when I say.

## Hand back

Commit on `port1r5`. Your final message is the report, at most 450 words: A1 as counts by
class and the names of anything not a plain refusal; A2's two results; B1 with its
rule-out; B2's answer; B3's rows and their rule-outs; B4's lines; the runs with counts and
real/user/sys seconds; what you did not run; the head; the tree clean and nothing of
yours running. The whole detail in `port1-round5-detail.txt` in your report folder, times
from `date`, every figure from a command's own output.
