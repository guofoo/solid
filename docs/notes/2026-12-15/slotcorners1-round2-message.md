# slotcorners1, round 2: what follows keeps its side (message to the same Codex engineer), 2026-12-15

Review BK read `slotcorners1` at `c17c9d3d` and it is **not clean**. Decision **N-371**
(the last row of `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` in the main
checkout) is the ruling: read it first, then the report
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/review-bk-slotcorners1.md` with
its scripts, outputs and parts in `review-bk-slotcorners1-evidence/` beside it.

    work in:     /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `slotcorners1`; your session's own directory is another: use this one by its absolute path)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/

What held: the ten replays against dimensions placed by hand, the 17 cells, three
Returns, Undo, and everything else that uses the code you changed, byte for byte.

## What was found

**1. A wrong shape accepted, new with the branch.** A rectangle drawn with Line,
(10,10)-(50,30), with an Offset copy at 5, (5,5)-(55,35):

| Typed | Where | The branch gives | The hand figure | `main` |
|---|---|---|---|---|
| `35,5; 85,5; 85,35; 35,35` | the copy | seed (30,10)-(80,30), 50 wide | seed (40,10)-(80,30) | refused |
| `40,10; 80,10; 80,30; 40,30` | the seed | copy (35,5)-(75,35), 40 wide | copy (35,5)-(85,35) | refused |
| `11,5; 49,5; 49,35; 11,35` | the copy | seed (6,10)-(54,30) | seed (16,10)-(44,30) (a Length of 38 by hand) | refused |
| `10,10; 50,10; 50,30; 10,30` | the copy | seed (5,5)-(55,35) | seed (15,10)-(45,30) (a Length of 40 by hand) | |

The bar says "Updated outline". The cause: `offset.rs` stores the Offset of a straight
side as `DistanceToLine(a, e.id, distance.abs())`, a distance without a side; with the
typed loop held the solver takes the nearer of two poses for what follows, and every
relation, datum and id is still equal, so `edit_sketch_checked`'s check passes. The
grid's Offset cells all grow by ten on both sides.

**2. Refusals new with the branch.** `SketchEdit::Corners` replaced the former solve
(`None => solve_edit(None, first[2])`) instead of following it, and `solve_corners`
holds a loop of lines at the six decimals typed with no second attempt. Reached on
`main`, refused on the branch: the slanted slot moved 10 mm and the equilateral
triangle `0,0; 60,0; 30,51.961524` (the tuples are in the report). A copy of a Ring of
three is refused on both builds.

**3. `main`'s.** A fifth corner typed on a Row copy is accepted and the Row's recipe
(`patterns`) leaves the file; on the seed it is refused. The check compares
`constraints` and `datums` and not the recipes.

## The laws (N-371)

**Law 1: what follows keeps its side.** After a typed edit of a sketch, every relation
that can be met in more than one pose, and that has a member the solve moved and the
person did not type, is met in the pose it was in before.

- *By construction.* One function over the engine's closed list of relations
  (`Constraint`), a match with **no default arm**, answers a relation's pose in a
  sketch as a sign, or as "one pose only". The one place where a typed edit's result is
  accepted (the check in `edit_sketch_checked`, which sees the sketch before and after)
  compares them, for **every** route that solves a typed field: Corners and
  `rectsize1`'s Width, Height, Diameter, U and V alike. A result with a changed pose is
  not taken. Say in the hand-back, for every arm of that match, why it has one pose or
  how its sign is read.
- *Reach.* Where a pose that keeps the side exists, it is reached, and it is the hand
  figure. The means are yours (walk the typed change in steps from the old tuple, start
  what follows from the typed loop's own displacement, a signed residual for the one
  solve, another), in the model or in `crates/engine/src/sketch/solver.rs`. **No change
  under `vendor/`.** The check is the guarantee; the means only decide how often it
  refuses. If reach cannot be had without a change under `vendor/`, stop at the check,
  refuse with the true sentence, and say what the change would be.
- *Refusal.* Where no pose keeps the side (a copy typed narrower than twice its
  offset), the edit is refused, the file is byte for byte what it was, and the sentence
  names the Offset and gives the value the field stays at.
- *What the person typed is theirs.* A relation between typed members and members that
  did not move (a distance to a fixed line, the origin) is not this law's: do not
  refuse there what `main` takes. If you find a case where `main` itself lets what
  follows change sides (a typed Width or Diameter with an Offset copy is the first
  place to look), it is in the class: the check holds it, and the hand-back says so.

**Law 2: nothing reached before is refused.** The former solve is tried first and taken
when it puts the outline where it was typed; the hold is tried where it does not. Every
typed Corners that the build before the branch reaches gives the same file. Measure it
once as the reviewer did (a build with your model change reversed against your build):
every cell of the grid and the report's side probes; where the build before reaches,
the bytes are equal.

**Law 3: a typed Corners that would drop or change a recipe (Row, Ring, Mirror, Offset)
is refused, on a copy as on its seed,** with the sentence the seed already gets, and
the file unchanged.

**Listed, not asked of this round:** an outline with copies whose corners are not exact
at six decimals (slanted, a Ring of three) refused where a dimension reaches. If it
comes with law 2, say so; if not, the changelog says it in plain words and its line
"Select a side of a sketch copy made with … Ring and edit Corners. The original follows
the copy" is made true.

## The table

Generated from the lists, through the app's own drawing and copy commands and
`commit_fields`, as your grid is; expected figures written by hand:

- every field that solves a typed value (Corners, Width, Height, Diameter, U, V) ×
  every relation your match gives more than one pose, made by the tool that makes it ×
  typed from the seed and from the copy × a move further than the distance, a narrowing
  past it, a typing onto the partner's place, a growth, and a narrowing that no pose
  can keep (refused);
- the report's slanted slot and triangle (law 2), and a corner added and a corner
  removed on each of the four kinds of copies and their seeds (law 3);
- red first: show which cells are red at `c17c9d3d`.

## First, `main`

`main` has moved (`barfit4`, the status bar's words: app only, no model or engine
file). `git merge main` in the worktree first; `git merge-tree` shows no conflict. The
changelog's pieces all stand under "v0.34.6 (in work, untagged)"; no line of `main` is
lost.

## Runs, at your final head on the merged tree

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop: the
build; the grid (`cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields`);
your twelve model sketch targets and `--lib -- document::sketch`; the engine's whole
crate if you change a file of the engine; the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
**the model's whole crate and the app's whole crate, once each**
(`cargo test --release --offline -p solid-model --no-fail-fast`,
`cargo test --release --offline -p solid --no-fail-fast`: the runs decisions N-342 and
N-367 ask for; the review will not repeat them); `tools/gate/volumes.sh`;
`tools/gate/demos.sh`. Each law's code taken out alone: its cells fail on content, and
the hold's 17 again.

In hidden windows (a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended
with `quit`; the binary has no `--help`): the four rows of the table above and the
narrowing no pose can keep, each against a dimension placed by hand on a twin drawing
where one exists. Read every value whole with the node's `json=1` form and read typed
text back before Return (the last rule of
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`).

## The cut

If the next read finds a wrong shape again, the hold stays only for the cells the
table proves and every other typed Corners goes back to `main`'s refusal. Build so
that this cut is one condition.

## Hand back

`report.md` and its substance as your last message: the head and commits (the merge
named); for each law what was built and where; every arm of the match and its pose;
the means chosen for reach and what it cannot reach; the measurement of law 2 (cells,
equal, different); the table's size, its red cells before, its counts after (reached,
reached with a sentence, refused, one too many, wrong); each run's command, passed,
failed, ignored, seconds; each take-out and what failed; the hidden windows' figures
against the hand figures; the changelog as it now reads; what you did not run; the tree
clean, every hidden window ended with `quit` and seen gone, nothing of yours running.
