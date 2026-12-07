# `sketch9c`: where the pointer is after a click, said whole (decision N-149)

Sent at 16:39. To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D
CAD application in Rust on the Makepad framework. The branch `sketch9` repairs what the
Line tool's status and preview say of the segment the next act makes. Two engineers have
worked on it and a reviewer has read it five times; what it set out to do holds. Three
narrow faults keep it from merging, they have one root, and after a third round the work
goes to a fresh engineer (decision N-103): you take them, on the same branch, without the
earlier engineers' context. The rule is written; **you check it against the code before
you build it, and you say where it cannot be kept**. Twice today a ruling of the
architect's on this branch had a consequence nobody had asked about; the first thing asked
of you is to look for the third.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-103, N-140,
N-144, N-145, N-147, N-148 and **N-149 (the rule you build)** at the end of
/Users/edwardtan/git/solid-new/docs/DECISIONS.md ; then, in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : **`review-af-sketch9-5.md`** (the
reviewer's fifth report: E1, E2 and E3 at its top with steps, its table of the double
click, and its sections 3 and 4 are your starting point), `review-af-sketch9-4.md` (D1,
D2, D3), and `sketch9b-handback-3.md` (what the last round built). The reviewer's saved
parts are in `review-af-4-parts/` and `review-af-5-parts/` (work on copies).

## What is there (branch `sketch9`, head `d491db9b`)

`app/src/sketch_tools/next.rs`: `Drawing::next_line` makes the segment the next act would
make from the last corner, the pointer, the Size field's text and Alt; `shown_next`,
`words`; `typed_click` (a click with a size in the field is its Return, and empties the
field; afterwards the pointer is kept where the click was); `field_makes_next`,
`typed_passes_the_start`. `app/src/sketch_tools/path.rs`: `double_click_line` (the second
click of a double click, known by the event's own count, ends the chain), `typed_line`.
`app/src/sketch_tools.rs` about line 190: a click whose placed point is the last corner is
refused with "Choose a different corner". `app/src/sketch_tools/relations.rs`:
`place_tied`, `place_untied`, `place_landed`. `app/src/sketch_ui.rs`: `show_drawing_cue`,
`on_curve_status` (the tail "The point goes on ...; hold Alt to place it free", and since
N-148 the sentence "The typed size is used; empty the Size field to place the point on
..."), `sketch_alt`. Tests beside them: `next_tests.rs`, `typed_click_tests.rs`,
`shape_tests.rs`, `typed_line_tests.rs` (a Line table of 1104 cells, a shape table of
224, named cells).

## The three faults (the reviewer's steps are in its report)

- **E3**: Line, (0,0), (20,0), type 50, two clicks at (20,30) 1.5 s apart: (20,0)-(20,50),
  then (20,50)-(20,30) lying over it; `main` refuses the second click. A quick double
  click is right; a slow one is this.
- **E1**: with the pointer still on the last corner and a size typed, the status says
  "... empty the Size field to place the point on the Horizontal axis, at (20, 0)"; doing
  so ends the chain or is refused. With the field blank the plain tail is false in the
  same place (on `main` too).
- **E2**: an existing Line (30,2)-(40,10); Line from (0,0), hover (30,2), type 50, click.
  The cue then says "Segment 20.1 mm at 174.289 degrees, 2 corners" with no tail, before
  and after a 1 px move; a click there joins Point 92 and ends the chain.

## The rule (N-149), point by point

1. **A click with the field blank whose pointer has not left the reach of the place of the
   chain's last click makes nothing and says so**, as a click on the last corner does.
   The second click of a double click still ends the chain. With a size typed nothing
   changes: the typed segment, as the cue shows it. "The reach" is the one the tool
   already uses for "on the last corner": say which it is.
2. **In that state, and with the pointer on the last corner, the cue says what a click
   does there** and draws no segment to the pointer; neither form of the tail is said.
   The words are yours, true in both states.
3. **The tie the cue speaks of is what the click's own placement would find where the
   pointer is**: the tail, the marker, that a click joins a point and ends the chain, that
   it closes. It is made anew whenever the cue is made (the field filling or emptying,
   Alt going down or up, the state of point 1 ending), not kept from the pointer's last
   move. Say first where the tail's value is kept today and why E2's cue has none.
4. **One table from the lists that define the state** (N-103), beside the tables there
   are, which keep passing: the field (blank; a size; a text it cannot read) by where the
   pointer is (free; on something a click ties to: a point, a line, an axis; on the first
   corner; on the last corner; not yet out of the last click's reach after a plain click,
   after a click the two-degree rule brought onto an axis, after a typed click) by the act
   (a click; a double click; two slow clicks; Return; Escape). Each cell asserts what is
   made, read from the document, against what the cue said before the act: the segment's
   words, the tie, and "nothing". E1a, E1b, E2 and E3 are cells by name that fail on
   `d491db9b`. With your change out piece by piece, the counts.

## Before you build: about thirty minutes, then a first word

Check the rule against the code and send a first word of a few lines (hand back; you
will be resumed):
- every place that takes the last corner to be under the pointer after a click, or
  measures from one where it means the other (the reviewer and the last engineer found:
  the double click's reach; the cue after a typed click; the tie after it);
- my reading, not tested: on `main` a slow second click after a click that the two-degree
  rule brought onto an axis draws a stub from the corner to the pointer. True or not, on
  the frozen build;
- any cell of point 4's lists where, under points 1 to 3 as written, the screen and what
  is made would still differ, or where the rule would refuse something a designer plainly
  means (the pointer resting on a point they want to join right after a typed click:
  under point 1 they must move away and back: say if that is worse than it sounds);
- how many cells the table has.
If the rule holds, say so in a line and go on without waiting.

## What stays as it is

Everything the five reads confirmed: `next_line` and its tables, the typed click, the
double click by the event's count, Escape, the shapes, the trial of a direction only
where it can be redundant, the receipts. `crates/` and `vendor/` are not touched; no
stored file changes.

## Evidence

The app's whole test crate; the 25 demos that sketch through `tools/gate/demos.sh` (the
list is in `sketch9-handback.md` in the notes folder); the model's `opens_as_main` and
`sketch_file_roundtrip`; on the hidden window E1a, E1b, E2, E3 and the reviewer's D1,
status word for word and what is saved, and the designer's seven typed lengths (the
receipt "3 horizontal, 4 vertical, 7 length ...", Fully constrained, the revolve's
49008.845 mm3). Every test or demo whose expectation changes: old and new. One heavy run
at a time. Logs under your scratch folder, each with its commit at the top; never cut a
run's output with `head`. The changelog's section under `## v0.34.2` brought in line,
with its known list.

## Where

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/tester , on the branch `sketch9` at
  `d491db9b` (`git branch --show-current` says `sketch9`; `git status --short` is empty).
  You commit there, on that branch only.
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/sketch9c (it exists).
- The build before the branch, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5309ecaf (`solid`,
  `solid-remote`).

## Rules that are not negotiable

`../mp/makepad`, `../mp/relax` and `../solid` are read-only; `vendor/` is not touched; no
network requests, no installs, no external crates. **Never type `patch`** (in this shell
it is an alias that fetches a package from the network: use `git apply` / `git apply
-R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. Offline builds with
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time, **in the foreground of your own turn: never leave a run in the background and end
your turn.** If the architect says "stand still", finish the command you are in and
start no build, test, demo or app until "go on".

UI code reaches geometry only through `engine`; the UI thread never blocks. A test waits
for a fact, never on the clock, and takes its temporary folder from `TempPlace`.

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, or a new path, in your scratch folder> > app.log 2>&1 &` (it prints
`[makepad-remote] pid=N`; drive it with the `solid-remote` beside that binary;
`demos/lib/` shows how fields are typed, the pointer moved and text read), and stopped
with `solid-remote N quit` (confirm with pgrep that it has gone). **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. If this session's permission check refuses a command, do not work round it: list
the step as not run and say what was refused.

Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or under
`docs/notes/`. Never `git add -A` or `git add .`: add the files you mean. Times from
`date`. Honest reporting: a failure is a failure, a skipped check is skipped, and every
figure in the hand-back comes from a command's own output.

About two hours.

## What to hand back

At most 300 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; what the reach is and where the state of point 1 is kept; where the tie is now
made; the table (cells; failing on `d491db9b`; failing with each piece out); the window
rows, each in a line; each changed expectation; the suites and the demos with counts
from the logs; what is left.

## The engineer's first word (16:46) and the ruling (16:47; decision N-150)

Nothing built yet. The rule holds in substance; four cells still differ.

What assumes the corner sits under the pointer after a click:
1. `sketch_tools.rs:190`: "Choose a different corner" refuses only when the placed point
   equals the last corner (E3).
2. The tie is kept in `Editor::on_curve` (`features.rs:56`), set only by
   `sketch_hover_at` in `actions.rs` on a pointer move. A click's own status
   (`drawing_effect`, the `Effect::Preview` arm) is `drawing.status()` with no tie (E2).
   Typing or Alt then reuses the tie found before the click (E1a, E1b).
3. With a size typed `view_snap_points` is empty, so the hover's snap is Grid and the
   document names the axis under the last corner: rule 3 needs the snap a blank click
   would get.

The reach: the view's 8 px snap radius, held in mm by `Drawing::reach` with each hover;
the place of the last click is kept in `Drawing` and cleared on the first hover farther
away.

**The architect's reading in N-149 is false on both builds**: a 2-degree click keeps its
corner at the clicked place and the slow second click gets "Choose a different corner";
the saved line is (0,0)-(30,0) (`sketch9c/w0/main.out`, `branch.out` in the scratchpad).
Instead: after that click the preview draws the line to (30,1) where the cue had drawn
(30,0); `main` is the same.

Cells that still differ under rules 1 to 3: (a) the pointer on a middle corner, field
blank: the cue shows a segment, the click says "That corner is already in this chain"
(`main` too); (b) on the first corner with only 2 corners: the cue shows a segment, the
click says "needs at least three corners"; (c) the 2-degree preview above; (d) Alt: a
free click within 8 px straight after a corner would now make nothing.

The table: 3 x 9 x 5 = 135 cells. Proposal: rules 1 to 4 for the Line in its straight
stage; (a) and (b) cued in their own words; rule 1 under Alt; (c) listed.

**Ruled (N-150):** the proposal, whole. And on its point 3: what a pointer snaps to is
decided by one function, asked by the click and by the cue; if it is the view's, a
read-only way to ask it may be added in `crates/viewport` (that crate's tests are then
run); a second copy in the app only with the reason the two cannot differ and a test on
the real path.
