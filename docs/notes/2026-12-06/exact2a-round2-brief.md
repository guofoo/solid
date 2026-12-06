# `exact2a`, second round: the settle belongs to a pose that is stored

To the engineer of `exact2` / `exact2a`. Reviewer Z read `exact2a` at `798c311f`
(`review-z2-exact2a.md` in this folder: read it whole, with the architect's call at its
end). Your answers to its first findings 1, 3 and 4 hold, the merge's conflict is resolved
as `trim2` needs it, and the second settle moves nothing visible. Two things come back.

First, a plain one. Your hand-back said "`dimensions.rs` and `fully-fixed-edits.tsv` are
main's". The second is not: `git diff bc746045 798c311f --
crates/model/tests/fixtures/fully-fixed-edits.tsv` shows six rows changed, three of them to
the sentence the reviewer had already called false. A statement about a file in a
hand-back is made from a command run for that hand-back, and its output is what you say.

## Rulings

**G1. A settle is for a pose that is stored.** The settle stage (decision N-119: what the
relations make one is stored as one, solved on to the floor) runs today inside
`solve_using`, so every solve pays it: the reviewer counted, on the channel's 291-relation
sketch, one drag tick at 11 to 17 solver calls and 8 to 41 iterations against `main`'s 1
and 1 (16 to 47 times the row evaluations), and on `four-trim-main.solid`, where the settle
cannot reach the floor, 200 iterations a tick against none, a Trim at 103 times and a
refused relation at 34 times. Drags, relations and Trims are solved on the UI thread.
- A tick of a drag shows a pose and throws it away: it is solved as on `main`, with no
  settle. The drag's end, whose pose is stored, settles once.
- A refused edit stores nothing: no settle.
- A trial or an inspection (`sketch_state`, a drag's preview, what a Trim or a relation
  would do before it is taken) stores nothing: no settle.
- An edit that is taken, a drag's end, and opening where opening may already change a
  pose: these settle, as now.
In the hand-back: every caller of the solve, by what it is for and whether its pose is
stored, and whether it settles, as a table.

**G2. A settle that cannot reach the floor stops when it stops gaining.** On the
four-trim cell both settles run to the 100-iteration cap and their pose is thrown away.
A settle ends when it no longer gains (you choose the test of a stall and say it), not
only at the cap. Say what a stored edit then costs on that cell (it was 200 iterations),
and hold that figure by a count in a test.

**G3. The second settle of `798c311f`** (without the holds, after the floor with them)
stays, for a stored pose only. The one cell it was made for still holds, and still fails
with it out.

**G4. The cost is held by counts** (decision N-078: solver calls, iterations and row
evaluations, never seconds), in a test of the model or the engine that reads the
engine's own counters (add them if the engine has none; the reviewer's instrumenting
script and its cost probe are in `review-z2-work/instrument.py` and `rz_cost.rs.txt`: read
them, write your own):
- a tick of a drag, a refused relation, a refused Trim and an inspection: zero settles,
  and no more solver calls and iterations than the figure recorded from `main`
  (`bc746045`) for the same step, on the channel's sketch, the bracket's, the bushing's
  and `four-trim-main.solid` (the reviewer's table has `main`'s figures; record them
  yourself from a build of `main`);
- a stored edit (a size typed, a relation taken, a Trim taken, a drag's end): its counts
  beside `main`'s, each row of the reviewer's table again; a factor above 2 in row
  evaluations is repaired or explained in one line.
With G1 out the table fails: the count in the hand-back.

**G5. The six changed rows of `fully-fixed-edits.tsv` are not blessed in silence.** By
decision N-126 this repair is not held for the 12- sentence (the filter's round answers
it). But three rows now expect "... Conflicts with Angle 1 = 0°, Angle 5 = 162°, Length 7
= 3 mm, Parallel: Line 5, Line 1", and Length 7 plays no part. Those rows become a kept,
named fault in the test, as the kernel's kept faults are: a list that names each such
row, with `main`'s sentence beside it and one line saying why the present one is false;
the test asserts the present sentence for now and fails when a listed row starts to say
`main`'s (so the list is emptied by the filter's round, not forgotten). For each of the
other three changed rows (12+): old sentence, new sentence, and whether the new one is
true by your own judge (the named set cannot be met; with any one left out the rest
can). A row whose new sentence is false joins the list.

**G6. The loosening is as wide as its reason.** `old_files::is_old` now takes all 288
cells under `fixtures/opens-as-main/`; 276 of them still save to their own bytes on your
head. Only the 12 that move are old files, named, each with its largest move (the
reviewer: at most 9.04e-10); the 276 keep their byte check.

**G7. Not this round:** the link's 2 mm boss fillet (exact at 58287.470977 against the
reviewer's hand figure 58287.472096); the filter; sending relations and Trims of large
sketches to the sketch worker (F3). Do not start them.

## Setup and rules

- Your worktree /Users/edwardtan/git/solid-new/.worktrees/v015 , branch `exact2a` only
  (`exact2` stays at `0059c7b8`). Nothing is pushed; history is never rewritten. `main`
  will gain three repairs when v0.34.1 is tagged; I will ask you for a merge of `main`
  then. Do not merge it before I ask.
- Runs before you hand back, one at a time, in the foreground of your own turn: your
  count table with G1 in and (in a private copy) out; `trim2`'s tables (`trim_meetings`,
  `opens_as_main`, `sketch_file_roundtrip`, `sketch_tools`); **the whole test crate of
  every crate whose `tests/` or source you touched** (decision N-130): the engine's, the
  model's (once plain, once with `SOLID_SKETCH_COMPARE=1`), and the app's, which holds
  the drags of the window; `tools/gate/volumes.sh` (39); the demos that sketch
  (`tools/gate/demos.sh demos/<each>`: grep for "drag" and "sketch" under `demos/`). Add
  no `.solid` file under a folder that a recorded corpus covers without listing it in
  that record's own list.
- **A release check will run on this machine in the next hours and runs alone.** When I
  send "stand still", finish the command you are in, start no build, test, demo or app
  until I send "go on", and answer in one line. Reading and writing code is fine
  meanwhile.
- Every rule of your earlier briefs stands: offline builds with `CARGO_BUILD_JOBS=6`; the
  machine is shared with four other workers; never `patch` (`git apply`), nor `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip`; the binary only in the hidden `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=... SOLID_LOCK_DIR=... <binary> --remote <a copy of a file>` form (it has
  no `--help`: any other form opens a real window), ended only with `solid-remote N
  quit`; never kill, pkill or TaskStop a running app; never Save a document with no path;
  no network, no installs, no new crates; nothing edited in the shared checkout or under
  `docs/notes/`; a test waits for what it can observe and measures in counts; times from
  `date`; honest reporting.

## What to hand back

By your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"**: the commits; G1's table of callers in short (how many settle, how many do not);
G2's test of a stall and the four-trim cell's cost; G4's counts beside `main`'s for the
reviewer's fourteen rows, and the count failing with G1 out; G5's list (how many rows,
each 12+ row's verdict); G6's twelve names; every changed expectation; the runs with
counts, each from its command's own last line; what you did not run.
