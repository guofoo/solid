# Review BK, third read of slotcorners1 (message to the same Opus reviewer), 2026-12-15

Your second read found a free mirror line moved by a typed Corners, and decision
**N-379** applied N-371's cut as a law: with the typed outline held, a result is taken
only if everything else that moved is on a closed list of what may move; anything else
is refused as `main` refuses it. The engineer has built that. Read first, in the main
checkout (`/Users/edwardtan/git/solid-new`): N-379 (in `docs/DECISIONS.md`) and the
hand-back, `docs/notes/2026-12-15/slotcorners1-cut-handback-codex.md` (its tables are in
`slotcorners1-cut-evidence/`).

**The branch:** `slotcorners1` at **`c6d56eb4`**, in
`/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`: the engineer's `29814b38` with
`main` merged in by the architect (the names of a Loft's sides, `loftnames1`; no
conflict). Read-only as before: you change no file of the branch and commit nothing;
rule-outs in a private copy with a target of its own. Your folder is the one you had;
put this read under `sc3/`.

## This read is on the cut alone

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class (decision N-284). A review judges its branch (N-322).

1. **Replay your finding**, both routes, on hidden windows: the rectangle, the
   centreline with only Vertical on it, Sketch Mirror; Corners typed on the seed and on
   the copy. Refused, the file byte-equal, the sentence `main`'s. Then the same with the
   centreline fixed: reached, on the hand figure.
2. **The cases you expected and did not run:** a Ring about a free point; a Mirror of a
   slot about a free line; a Row along a free guide. And the arms you listed as not
   tried: a Length on a line whose direction nothing holds, an Equal pair, a Midpoint,
   HorizontalPoints, DistanceToRound from a point, a Distance of two points with
   PointOn in a form not tied to an axis.
3. **The list** (`crates/model/src/document/sketch/fields/pose/held.rs`,
   `keeps_construction`): read it against N-379's law. For each entry the engineer
   permits to move (the typed perimeter; Offset, Row and Ring partners; Symmetric about
   a still axis; Coincident; FilletCorner; Tangent and TangentAt; PointOn carrying a
   filleted outline) try to make a drawing where that permission lets something nobody
   typed move to a place a hand dimension would not put it: a Tangent circle that also
   holds something else; a Coincident point shared with an unrelated outline; a
   partner's partner. Is "moved" at 0.000001 mm the right side of every case you have
   (a move of 0.0000005)?
4. **The three cells that changed** from reached to refused
   (`Axis-Corners-true-Onto`, `Axis-Corners-false-Onto`, `Axis-RectV-true-Far`: a
   centreline that had moved from V 3 to -2, 8 and 33 in round 2's table). Round 2's
   table held them as reached. Say what their expectation was then, whether it was a
   figure written by hand, and whether any other cell of the 750 expects a state in
   which something nobody typed has moved.
5. **Nothing reached before is refused, except by the law:** the 497 cells still
   reached are the same files as at `418d5a19` (take a sample of twenty across the
   kinds, byte for byte against your `bin-trial` build of the second read), and on
   `main`'s model the 24 new fixed controls are refused, as the hand-back says.
6. **The take-out:** `keeps_construction`'s check removed alone fails 27 cells on
   content. One step to the side: remove one entry of the permitted list (Symmetric)
   and see which cells fail.
7. **The changelog's sentence** against the build: what is refused, and that a typed U
   or V, a Length or fixing the centreline reaches the shape.
8. **The merge with `loftnames1`:** nothing of yours to re-read there, but the grid and
   the model's sketch targets run on the merged head.

## Runs (four threads, offline, release)

The build; the grid
(`cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields`);
the model's twelve sketch targets and its sketch unit tests, as in the hand-back; the
source guards. **Not yours:** the app's whole crate, the volumes and the demos (they are
running at `c6d56eb4` on another machine), and the model's whole crate.

## Report

Your last message is the report, in full: each probe with its steps and what was read
(values whole, the node's `json=1` form; typed text read back before Return); each
take-out; each run's command, passed, failed, ignored, seconds; every probe you did not
run; how many hidden windows, each ended with `quit` and seen gone; the tree clean,
nothing of yours running. The rules of your brief hold
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`).
