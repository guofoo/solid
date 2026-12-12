# Review AP: the branch `arc1`, read by an engineer who wrote none of it

From the architect, 2026-12-12. You are a reviewer on a 3D CAD application in Rust (the
project is at /Users/edwardtan/git/solid-new). The branch was written by an engineer of
another kind than you (a Codex agent); you start without its context, and that is the
point. You change nothing in the repository: findings only.

## What the branch is

`arc1` repairs what a designer met by hand on the tagged build v0.34.2: Arc pressed in the
middle of a Line chain made a three-point arc with no Tangent, where the changelog said the
arc "is then made tangent by itself" and where a SolidWorks user expects a tangent arc. A
link's outline cost the designer three Tangents and a radius added by hand. Decision N-188
and the brief gave five rulings: (1) Arc pressed while a chain has a last side starts an arc
tangent to that side, says so in the cue before any click, ends in one click, adds the
Tangent and the join, says both in the receipt, and the chain goes on from the arc's end;
(2) Arc pressed again after such an arc is tangent to the arc; (3) Arc with no chain stays
the three-point arc and its cue says which it is; (4) where the tangent arc does not exist
or is degenerate, the cue says so and the click makes that or nothing, never an arc that is
not tangent under a cue that says tangent; (5) no preview (listed as a known problem), and
Undo takes the arc and its relations as a side is taken today.

Commits (`git log --oneline main..arc1`): `9d8c0d3f` (the repair: `app/src/sketch_tools/`
with a new `tangent.rs` and `tangent_tests.rs`, and two additions in the model:
`DrawRelation::TangentArc` in `crates/model/src/document/sketch/drawing.rs` and a naming
query in `names.rs`), `ee60bcdf` (changelog under v0.34.4).

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md: the rules, and what a reviewer does ("A
   reviewer replays the known faults, puts each back to see the tests fail, goes one step to
   the side, and lists every probe it did not run"; "A review is clean when it confirms no
   loss of work and no wrong part or number").
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-11/arc1-brief.md (what the engineer
   built from) and `by-hand-13-report.md` beside it, finding 1 (the designer's own steps).
3. /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/arc1-handback-codex.md (the
   engineer's word: every claim in it is to be checked, none believed).
4. /private/tmp/claude-501/s/283008210176/scratchpad/codex/common-rules.md: **the rules that
   are not negotiable. They bind you as written, with three changes for a reviewer:** you
   commit nothing; "your worktree" and "your report folder" are the two named below; where
   it says the whole runs are made once on the final head, yours are listed below.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v019 , detached at
  `66cfbde3`**: a trial merge of `arc1` (`ee60bcdf`) into `main`, on no branch. It merged
  without a conflict. This is the tree that would land, so every run and every rule-out is
  made on it. `git diff main...arc1` is the branch's own change. Before your first build run
  `cargo clean --release` there (the folder holds another build's leftovers). You may add
  probe tests and take repairs out there while you work; **before you end it is as you found
  it (`git status --short` empty, HEAD `66cfbde3`), and you commit nothing.**
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/** (probe
  sources, private copies, logs, the app's data and lock folders, parts, pictures, your
  report).
- A frozen build of v0.34.2 as tagged, to see what the tagged build does:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/ (`solid`,
  `solid-remote`). The same rules for starting and stopping it.
- Your share of the machine is four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
  before every cargo command and before the demo and volume scripts. Another reviewer is
  making whole runs beside you: expect the app's whole crate to take hours.

## What to do

1. **The designer's steps, on the hidden window of your build:** Line; click (0,0); click
   (30,0); press Arc; read the cue; click (30,20); read the receipt; Escape; read the
   relations and the saved file. By hand: start (30,0) heading +x, end (30,20): centre
   (30,10), radius 10, a half turn. Then the same steps on the frozen v0.34.2 build, to see
   the fault as it was.
2. **Each piece put back.** The chain's Arc back to three points (the engineer: five tests
   fail, among them one saved curve where two are expected); the Tangent left out (four
   fail). See them fail on what they assert, by a run. Say what the "160 saved direction and
   snap cases" are and whether they assert the saved arc's centre, radius and ends against
   a figure worked independently of the code under test (the tangent arc from P with unit
   direction d to Q has its centre at P + r n, n perpendicular to d, r = |Q-P|^2 /
   (2 (Q-P).n)): work ten of them yourself, odd angles among them.
3. **One step to the side.** At least these; add your own:
   - *The link,* as a designer would draw it: a line, Arc, the arc's end, a line back, Arc,
     close on the first corner; no relation added by hand; Extrude 10. The engineer reports
     25068.583 mm3 (by hand: radius 15, centres 60 apart: (2 x 15 x 60 + pi 15^2) x 10 =
     25068.583). **How many Tangents does the saved sketch hold, at which of the four
     joints?** Then change one length and one radius: does the outline stay a link (tangent
     at all four joints, to 1e-9 in the angle between the tangents), or only at the joints
     the gesture made? What does a SolidWorks user get there? Report it plainly: it decides
     whether the designer still adds Tangents by hand.
   - *The close through an arc.* A chain that an arc ends on its first corner is a close.
     What rule does it go through, what does the receipt say, is a Tangent made at the
     closing corner, is any typed length traded or any corner moved, said or unsaid? The
     close's own tests (`close_tests.rs`) changed in fixtures only by the engineer's word:
     confirm by the diff that no expectation moved.
   - *Arc after arc* (ruling 2): two and three in a row, to the left and to the right; the
     saved relation there is a tangency at the shared point between two arcs; a hand figure
     for one; an edit of the first arc's radius keeps the second tangent.
   - *Ruling 4.* The end straight ahead on the side's line; straight behind; on the chain's
     own end (no length); a hair off the line (1e-6, 1e-4 mm: a radius of kilometres: what
     is made and said); the end on a corner already in the chain. The cue before the click
     and what the click makes; the chain as it was after a refusal.
   - *Other planes.* The engineer's table: which plane? The same steps on Top, on Right and
     on a face of a part whose sketch axes are mirrored or turned: the arc curves to the
     side of the click, in the saved file and on a frame of the window.
   - *The chain goes on.* After the arc the next click draws a line from its end: what
     relations does it get; Escape; Line pressed again; Arc pressed twice; another tool
     pressed while the tangent arc waits for its end; a typed size while it waits.
   - *Undo, Redo, Save, reopen.* One Undo takes the arc with its Tangent and join and the
     file is byte for byte what it was; Redo; a saved and reopened file holds the same
     relations; **no file version changed and every tracked part still reads** (the model's
     `every_tracked_part_round_trips`).
   - *Ruling 3.* Arc with no chain: the three-point arc as on v0.34.2, and its cue.
   - *History.* The engineer says the three builds agree and nothing regressed: the twelfth
     session's link met the 5 degree inference four times. Does the changelog piece now say
     truly what the known problem's sentence said falsely, without rewriting the old entry
     in place?
4. **What it must not have touched.** `app/src/sketch_tools/relations.rs` is also changed by
   two other branches (`close2`, the close of a chain; `points1`, typed ends). Confirm by
   the diff that this branch's thirteen hunks there are outside the close's functions
   (`add_only_what_holds`, `close_square` and what they call) or change nothing they do.
   Report what `git merge-tree --write-tree --name-only 66cfbde3 close2` and the same
   against `ab2a9d43` (the trial merge of `points1`) list (read-only; a conflict in
   `CHANGELOG.md` and `app/src/sketch_ui.rs` with `points1` is known: say what meets in
   `sketch_ui.rs`).
5. **The model's two additions** (`DrawRelation::TangentArc`, `last_line_and_arc_numbers`):
   read them. Is the UI reaching geometry only through `engine` (AGENTS.md, rule 3)? Is
   the choice between `Tangent` and `TangentAt` right for a line and an arc, an arc and an
   arc, and held by a cell each?
6. **The runs, on your tree:** the app's whole crate once (`cargo test --release --offline
   -p solid`) with `/usr/bin/time -p` in front: report its wall time and its user and sys
   CPU time; the model's whole crate (the branch touches its source), once more with
   `SOLID_SKETCH_COMPARE=1`; the 34 demos (`tools/gate/demos.sh`); the volumes
   (`tools/gate/volumes.sh`). The engine's suite is not asked if the diff does not touch
   the engine: confirm that by the file list.

## Hand back

Write your report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/report.md as you go (a run that
is cut short still leaves what it found). Your final message, at most 400 words: **clean or
not** first (clean: no loss of work, no wrong part or number, nothing said that is false);
the findings with steps and figures, worst first; what you confirmed, ruling by ruling; the
runs with counts, times and the head; every probe you did not run.
