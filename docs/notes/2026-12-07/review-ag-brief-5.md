# Review AG, fifth read: `refgone` at `6a63bd06` (decision N-176)

To reviewer AG, resumed in /Users/edwardtan/git/solid-new/.worktrees/audit , detached at
`6a63bd06`. The delta is `git diff 7f81a2c0..6a63bd06` (one commit, seven files, 254
lines in and 63 out: `crates/engine/src/edge_match.rs` 64, `app/src/patterns.rs` 13,
`app/src/edge_edit/tests.rs`, the model's `tests/refgone.rs` 117 and `cells.txt`, the
changelog 88). **A merge of `main` will follow on top**, with `status1` in it (both
branches change `app/src/patterns.rs`); I will send its hash, and item 8 is for it. The
engineer makes the whole runs on that merged head. Clean means: no loss of work, no
wrong part or number, no false sentence. You change and commit nothing.

## Read first

**Decision N-176** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my answer to
your fourth read. Your F2 was my rule's: N-171 (1) asked whose feature the end's face
was, and that was the wrong question. It is withdrawn.

## What is claimed

- `unheld`: a stored end is held where one of its faces stands at an end of the edge
  found (as at `bd24d89e`), or, with the body's recipe known, where none of its faces
  is made any more, their feature still stands, and another face of that feature (not
  one of the edge's own two) stands at an end of the edge found: the same end under
  another name. Otherwise it is said, whichever feature made it.
- The sketch's door (Edit Sketch, the line, Replace Reference on the same edge) is said
  on the sketch's row and in the changelog.
- `kept()` stays, held by a test of a Fillet that cannot be built.
- The changelog says the divider brought back ("has split") and your F3 as a known
  limit; your three probes are tests; the table's two rim cells say it again.

## What is asked, in this order

1. **Your F2 by your own parts** (`r4/parts/w0-web-20.solid`, `w1-web-40.solid`), on the
   hidden window: the row, the words, the length, the volume. The table's two rim
   cells (`cells.txt` against `bd24d89e`'s and `7f81a2c0`'s). **H1 still silent**
   (`r3/parts/link-curve5-redrawn.solid`; the notch cell). G1, the bracket, the hole
   deleted, shorter, both ends, the rim, the Chamfer: still said. The corpus: how many
   of 851 now, and which (it can only be the six of `bd24d89e` or fewer: one more is a
   finding, one fewer is to be explained).
2. **The clause "the same end under another name", both ways.** Silent where the edge
   did change: a cut with two circles on one edge and one circle deleted; a profile
   corner replaced by two lines; a rectangle deleted whole and drawn again larger or
   elsewhere; a curve deleted and its neighbour's side now at the edge's end. Said
   where nothing changed: every way of drawing a line again that you can make (the
   sketch closed and opened between; two lines drawn again; an arc; the whole profile).
   A feature suppressed, not deleted. A body with no recipe (an import): the rule of
   `bd24d89e`. For each: the row, the lengths before and after, the saved file.
3. **An end on the edge's own feature that is still made and no longer at the edge**
   (what N-171 silenced and N-176 says again): besides F2, an ordinary edit of a
   profile that moves a piece's end from one side to the next. Is the sentence true?
   Is it cleared by the door in one session? Would a designer call it noise: say so in
   a line; I ruled that a true sentence about a piece that changed is better than a
   Fillet that grows without one.
4. **The sketch's door** by your own steps of F1 (`r4/replace.py`): the row's words
   before, word for word (do they say how?); after: the row plain, the volume, the
   saved pick; Release Reference as the changelog says it. The Fillet's door of round
   4 unchanged.
5. **`kept()`**: read the new test; take `kept()` out: does it fail now? Is the path it
   tests one a designer can reach (a Fillet that cannot be built, kept by Return), and
   what does the window do there?
6. **Each rule out, by you**: the "another name" clause out (H1's cell fails?); the
   clause made "any face of the feature anywhere" (your F2 back?); the sketch row's
   door words out. One whose removal fails nothing is a finding.
7. **The changelog's section**, every sentence against what you ran: the rule as N-176
   states it; the sketch's door; the divider brought back; F3 as a known limit; nothing
   left of "an end on the edge's own feature says nothing" or of "no door".
8. **The merge of `main`, when I send its hash**: `git show` of the merge and its
   resolution of `app/src/patterns.rs`. `status1` (decision N-165) classes each notice
   where it is made: "ends elsewhere" must be its first kind (something is missing:
   health, short). On the hidden window, on G1's part: the notice in the status as
   state after an unrelated edit, a selection, Undo, Save and reopen; waiting behind an
   open sketch and behind Delete's question; gone in the take the row is plain (after
   the door). A count and "ends elsewhere" on one part: both said, by name. No test of
   either side dropped in the merge (`-- --list` against both parents).
9. **Runs**: the model's `refgone` and the Delete table; the engine's `edge_match`; the
   app's `edge_edit` and `patterns` tests; the two file tests. The engineer's whole
   crates, the volumes and 34 demos on the merged head are relied on: say so.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r5 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About forty minutes for items 1 to 7 and 9; item 8 when the merge comes (if it has not
come when you finish, hand back without it and say so). Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/review-ag-refgone-5.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then the items
each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
