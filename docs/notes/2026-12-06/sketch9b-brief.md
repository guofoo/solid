# `sketch9b`: the preview is the segment the next act makes; a direction is tried only where it can be redundant (decision N-144)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. The branch `sketch9` repairs how a chain of lines drawn
by typed lengths gets its Horizontal and Vertical relations. Another engineer built it in
three rounds; a reviewer read it twice. What it set out to do holds. Two things keep it
from merging, and after a third round the work goes to a fresh engineer (decision N-103):
you take those two things, on the same branch, without the first engineer's context. The
rules are written; you build them and say where one cannot be kept.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-103, N-140 and
**N-144 (the two rules you build)** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md ;
then, in /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ :
**`review-af-sketch9-2.md`** (the reviewer's second report: its table in section 3, its
sections 4 and 5, and "Findings, worst first" are your starting point; every finding has
steps, pictures' names and a saved file), `sketch9-brief.md` (what the branch was asked:
rules B1 to B5 still stand), and `sketch9-round2.md` and `sketch9-round3.md` (what rounds
2 and 3 were asked). The reviewer's five saved parts are in `review-af-2-parts/` beside
them (work on copies).

## What is there (on the branch `sketch9`, head `e6ddb809`)

`app/src/sketch_tools/` : `Drawing::square_by(from, pointer, free, typed)` decides whether
a segment is square, for the cue and for the segment; `show_drawing_cue` writes the
status and the preview; `typed_line` makes a segment from the Size field (a length, or a
length and an angle: "20 45"); `relations.rs` adds a chain's relations, and
`add_only_what_holds` keeps a direction only if the sketch has one freedom fewer with it,
asked on a copy of the document (`build_snapshot`, insert the chain, inspect), k + 1 times
for k directions. Tables: a 96-cell pointer table, 216 and 15 cells of chains,
`square_tests`, `held_tests`, `path_tests`, `typed_line_tests`.

## Rule 1 (N-144): the preview is the segment the next act would make, whole

Three rounds each repaired one way in which the cue and the line differ. They still
differ, because the cue is worked out *beside* the segment and not *from* it. The
reviewer's table (section 3) has the cases: "20 45" typed: the screen says "Segment 30 mm,
horizontal" with the preview on the axis, and Return makes a line at 45 degrees; "20 3":
the same cue, and a line at 3 degrees with no Horizontal; "50" typed: the screen says 30
mm (the pointer's length), the preview is 30 mm long, and 50 is made; the pointer snapped
onto the start: "Segment 0 mm", and a typed length goes along +x with no word.

What is asked:
- **One function makes the segment the next act would make**: from the start, the
  pointer, the text of the Size field (nothing; a length; a length and an angle; text
  that cannot be read), and Alt. Its value is the whole segment: the end point, the
  relation it gets or none, the dimensions it gets.
- **The preview is that segment drawn, and the status is that segment said**: "Segment 50
  mm, horizontal, 1 corner" with the preview 50 mm long; "Segment 20 mm at 45 degrees";
  with nothing typed, what a click here makes (the click's 2-degree rule, unchanged).
  With text that cannot be read: what Return would then do, in the words the tool uses
  for it today.
- **The act commits that same value.** Nothing else computes a preview, a word or a
  segment for a Line. If the code keeps a second place that does, that is the fault: say
  where each was and what is left.
- Alt pressed only together with the act: if the window is told of the key going down,
  the cue follows it at once; if it is not, say so and it is listed as known.
- The click's rule and the typed segment's reach (8 px of the axis through the start, or
  2 degrees; within reach of both axes only the 2 degrees count) are **not** changed.

Held by the pointer table with one more list, **the field's text** (nothing; "50"; "20
45"; "20 3"; "20 0"; "20 90"; "0.5in"; "abc"), by the next act, by the cells there are:
every cell asserts that the end made is the preview's end, that the relation made is the
one the status said, and the status word for word against an oracle written in the test
from the made segment alone. Each of the reviewer's rows in section 3 is a cell by name
that fails on `e6ddb809`. With your change out, how many cells fail.

## Rule 2 (N-144): a direction is tried only where it can be redundant

The reviewer typed a chain of 20 into the largest tracked sketch (channel, Sketch 2: 98
curves, 291 relations) and closed it with Return: **150 s on this head against 8 s on
`main`**, the sketch answering only "Solving sketch" meanwhile. The code asks k + 1
inspections of a copy of the document for k directions, and one inspection of that sketch
costs about what `main`'s whole close does.

The rule: **a segment whose far end is a new point of its own, tied to nothing that was
there, brings two freedoms, and its length and its direction take exactly those two: its
direction cannot be redundant, and it is kept untried.** Only a segment whose far end is
tied to something already there (the chain's close; a snap onto a point, a line or an
axis) is tried, as today.

What is asked:
- First, by counting on a copy of `review-af-2-parts/channel-chain20-head.solid` or by the
  reviewer's steps: how many inspections the close makes today and what one costs (CPU
  time), so that the 150 s is accounted for.
- The rule above, in the one place the trial is. **Check my argument against the code's
  own model of a segment** (its points, how it is joined to the one before, what a typed
  length and a direction are as relations): if a segment to a free point can be redundant
  in some way I have not seen (an arc in the chain, a tangent joint, a chain that starts
  on a held line), say which, with the cell, before building.
- **The tables run both ways and agree**: a test-only switch tries every direction as
  today; every cell of the 216, the 15 and the named ones gives the same relations, the
  same receipt and the same freedoms with the rule as with every direction tried.
- **The cost is held in counts** (decision N-078: never time): inspections asked at the
  close of a typed chain of 5, 20 and 40 segments closed by Return, closed by a click on
  the first point, and left open: a fixed few whatever the length (say the number), and
  a test that fails when it grows with the length.
- On the hidden window, the reviewer's own case in the channel's Sketch 2: wall time and
  CPU after Return, beside `main`'s 8 s, and the receipt word for word (the reviewer had
  "Outline added: 10 horizontal, 10 vertical, 20 length dimension").

Not asked, and not to be built: making one inspection of that sketch cheaper. That is the
solver's (another engineer); report what you measured.

## What stays as it is

The typed rule, the reach, the trial where it is still made, the guarded fallback, the
typed close's receipt, the Dimension miss sentence: all reviewed and held by tables that
fail with each taken out. They keep passing, unchanged. `crates/` is not touched
(`opens_as_main`, `sketch_file_roundtrip` pass as they are). No stored file changes.

## Evidence

The app's whole test crate; the 25 demos that sketch through `tools/gate/demos.sh` (the
first engineer's list is in `sketch9-handback.md` beside the brief); the model's
`opens_as_main` and `sketch_file_roundtrip`; on the hidden window: the designer's seven
typed lengths (the receipt "3 horizontal, 4 vertical, 7 length…", Fully constrained, the
revolve's 49008.845 mm3) and each row of the reviewer's section-3 table, status and made
segment word for word. A demo or a test whose expectation changes: old and new (a status
that now says the typed length instead of the pointer's will change some: list every
one). One heavy run at a time. Logs under your scratch folder, each with its commit at the
top; never cut a run's output with `head`.

## Where

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/tester , on the branch `sketch9`
  at `e6ddb809` (`git branch --show-current` says `sketch9`; `git status --short` is
  empty). You commit there, on that branch only.
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/sketch9b (it exists).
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
figure in the hand-back comes from a command's own output. The changelog: the branch's
section under `## v0.34.2: repairs (in work, not tagged)` says what is now true (the
status says the segment that will be made; the cost) and keeps its known list honest (the
Rectangle's receipt; Alt with the act, if it stays).

About three hours. At forty-five minutes, if either rule cannot be kept as written, hand
back a first word in a line or two (where, and why): the ruling is the architect's to
change.

## What to hand back

At most 300 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; where the one function is and what was a second place before; the table (cells;
how many fail on `e6ddb809`; how many with your change out); the reviewer's section-3
rows on the window, each in a line; the inspections at a close, before and after, in
counts, and the channel case in seconds beside `main`'s; whether the tables agree both
ways; each demo or test whose expectation changed; the suites and the demos with counts
from the logs; what is left.

## Addition at 13:09: rule 2 said exactly (decision N-145)

The engineer's first word, at 13:08, seven minutes in, nothing built: rule 2 cannot be
kept as written. A clicked line to a free point can have a redundant direction when it is
joined by an inferred Tangent to an arc whose shape is already held. Its cell (a unit
test; `sketch9b/probe2.log`, `probe3.log`, `probe_tests.rs` in the scratchpad): two fixed
lines L1 (10,-20)-(10,20) and L2 (8,10)-(30,10); Line from the origin; click (10,0); A,
an arc end at (10,10), its through point at (15,5); a click at (0,10), a free point;
Escape. On `e6ddb809`, each direction tried: Line 2 gets no Horizontal, Tangent(4,5) is
kept, freedom 1. With every direction kept untried: Horizontal(5) is kept and the
document leaves Tangent(4,5) out, freedom 1. The relations differ.

Ruled: a segment's direction is kept untried only when its far end is new and tied to
nothing **and** the segment has no inferred relation of its own beside its join (no
tangency at either joint, nor any other); every other segment is tried as before. The
engineer's case is a cell by name. Rule 1 does not depend on this.
