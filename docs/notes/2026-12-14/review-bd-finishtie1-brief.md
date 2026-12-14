You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BD:
one small repair, `finishtie1`, written by another engineer (a Claude agent). You wrote
none of it and you start without its author's context. You read it and run it; you change
nothing for good and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA   (detached at the branch's head, `377ff282`; `main` has moved only in `docs/` since the branch was cut, so this is what would land)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/

Read first: the rules of the house (the block after `---` at the end of this brief; every
line binds you); `docs/DECISIONS.md` rows N-284, N-322 and N-324 (in the main checkout,
`/Users/edwardtan/git/solid-new/`, which you read and never build in or edit);
`docs/notes/2026-12-14/finishtie1-brief.md` (what the engineer was asked);
`docs/notes/2026-12-14/finishtie1-handback-opus.md` (what it says it did; its print, its
strips and its put-back's log are in `finishtie1-handback-evidence/` beside it, its logs
in `/private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/`).

## The repair

When a fillet or a chamfer fails because the face beside an edge is too narrow, the
failure names that edge. Where two strips are equally narrow the name was decided by the
last bits of two figures, or by the body's order of edges: in three cells of the model's
`refgone` table on `main` the choice is noise. The rule (N-324): among the strips as
narrow as the narrowest to within 1e-9 mm, a picked edge before one the finish ran on to,
then the order of the feature's own picks, then the order along a pick's run. What a
strip's figures are is not changed. It is one commit, `git diff d02ce85f..377ff282`:
`crates/engine/src/exact/finish_width.rs` (`named`, `along`, a test of two bosses),
`crates/engine/src/exact/recipe.rs` (the picks passed in the document's order, each with
its chain), two lines of `crates/model/tests/refgone/cells.txt`, the changelog.

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number. Here the thing
  that can be wrong is a name: a failure that names an edge that is not the narrowest, or
  not the one the rule gives.
- **You judge the branch** (N-322). A fault that is `main`'s by a route this branch does
  not touch is reported apart and does not decide the first line.
- **Replay the known fault, put the repair back out to see its tests fail, go one step to
  the side, and list every probe you did not run.**

## 1. Replay and put-back

- With a temporary print in `shortage` (the engineer's `print.diff`, or yours), the strips
  of the three cells of `link.solid` (Sketch 1 dimension 4 to 26; Sketch 3 dimension 2 to
  22; Sketch 2 dimension 4 to 48): their edges, widths and needs to 17 digits, the picks'
  order in the file, and which one is named. Print out again before anything else runs.
- `named` replaced by `main`'s choice (the least ratio, then a wall before a face): the
  engine's `of_equally_narrow_strips_the_first_picks_is_named` fails on content, and the
  model's `refgone` differs from the record in exactly the two changed cells. Put back,
  `git status` empty, rebuilt.

## 2. One step to the side

a. **The order really is the document's.** On a copy of `link.solid`, reorder Fillet 1's
   four picks in the file (it is JSON) so that the bottom edges come first; make the two
   dimension edits by a test or a script; the failure now names the bottom edge in each
   tied cell, and the volume and every other word are as before.
b. **A narrower edge still wins.** A part where the edge run on to is narrower than the
   picked edge by more than the measure (say 0.01 mm): the run-on edge is named, not the
   picked one. And two picked edges whose widths differ by 2e-9 and by 5e-10: which is
   named, and is that what the rule says (the first is over the measure, the second
   inside it)?
c. **A tie between two edges run on to**, which no test holds (the engineer says none
   turned up): build one if you can (one pick on a tangent chain whose other members have
   equally narrow faces beside them, on either side of the pick at different steps) and
   say what is named. If you cannot build one in an hour, say so.
d. **A Chamfer**, and a finish with **no picks** (every edge): unchanged from `main`
   (compare the message on a build of `d02ce85f`, in your own copy, not in the main
   checkout).
e. **`along`** reads ends that touch within 1e-6 mm. A closed run (a rim, one edge), a run
   whose picked edge is in the middle, a run that branches: does every member get a step,
   and does the walk end? By reading, and by a small test of your own if in doubt.
f. **Stability.** Run the model's `refgone` three times: the two cells and the third tied
   cell name the same edge each time.

## 3. Runs (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

The engine's whole crate (`-p solid-engine`); the model's `refgone`, `refsay`,
`fillet_runs_on`, `lever_fillet`, `chamferend`; the app's `edge_edit` (`-p solid --
edge_edit::`); `tools/gate/volumes.sh`; `tools/gate/demos.sh demos/v0.12.sh demos/v0.34.sh`.
Not the model's or the app's whole crate: the architect runs everything once on the
merged tree.

## 4. The changelog

The two lines under v0.34.5 ("Which edge a failed Fillet or Chamfer names") match what
you saw, in words a user of the app would read.

## Hand-back

`report.md` in your evidence folder and your last message (at most 450 words): the first
line as above; the strips; the put-back's counts; each side step with what it read; the
runs with counts and seconds; what is `main`'s, apart; every probe you did not run;
`git status` empty and nothing of yours running. No window is needed for this piece; if
you start the app at all, only as the rules say.
