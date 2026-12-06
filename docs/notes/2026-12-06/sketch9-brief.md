# `sketch9`: lines drawn square stay square, and a click that picks nothing says so

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. A designer with ten years of SolidWorks used the tagged
build this morning and said: "Not yet without a guide. What trips a SolidWorks user first
is the sketcher." This piece repairs the two things that cost them most in a sketch. It is
a repair of commands that exist (v0.34.2, repairs): no new command.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-101, N-103 and
N-130 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md ; and the designer's report,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-11/by-hand-11.md : the
paragraph "Stepped shaft" in step 3 (its first bullet), finding 2 in "Findings", and the
line of small ones. The parts are beside it in `parts/` (`shaft-a.solid`,
`shaft-built.solid`).

## The two faults, in the designer's words

1. "Sketch Front, Line from the origin with typed lengths 10, 30, 5, 40, 3, 25, 12 and
   Return to close: 'Outline added: 1 horizontal, 7 length dimension, 1 coincident with
   the origin', area 1200 (right) but **6 degrees of freedom: no Horizontal/Vertical was
   added on the steps although I drew them square**. SolidWorks adds H/V while you draw."
   A line drawn by two clicks does get its Horizontal by itself (the same report, step 4:
   "Line from arc end to arc end (Horizontal added by itself)").
2. "Adding them by hand cost about 10 minutes: a click on a line that runs on an axis or
   under a dimension's label does nothing and says nothing (the status keeps 'Click a
   line to make it vertical'); the pick needs to be within about 1 px; one H click said
   'The relation is redundant. The sketch already holds it' for a line that was not
   held."

## What is asked, in this order

**A. The cause of each, shown by running, before any change** (a test of the app's state
as its own tests drive it, or the hidden window; in three sentences each, with file and
line):
- How a segment of a chain gets its direction when its length is typed, where a clicked
  segment gets its Horizontal or Vertical (`app/src/sketch_tools/`, the receipt "Outline
  added: ..."), and why the typed one gets none but the first.
- What a click in Horizontal, Vertical (and the other relation tools, and Dimension)
  asks for at its place, with what reach in pixels, what lies over the line in the two
  cases (a dimension's label; the sketch's axis) and what the Select tool picks at the
  same place.
- The "redundant" on a line that was not held: make it again on a copy of
  `shaft-a.solid` or by the designer's steps, and say what the sketch held at that
  moment. **You do not repair this one**: it belongs to the solver, which another
  engineer has in work (the branch `exact2a`). Report the steps, the file and the
  sentence, and whether your repair of the chain makes it go away.

**B. The rules (the architect's; say in the hand-back where the code could not keep
one):**
1. *A segment drawn by a typed length is drawn in the direction the pointer shows. Where
   that direction is the sketch's horizontal or vertical by the same snap, at the same
   reach and with the same cue as for a clicked segment, it gets the same Horizontal or
   Vertical relation a clicked segment gets.* A segment typed at any other angle gets
   none. One rule for both ways of drawing, in one place. The receipt counts what was
   added ("Outline added: 4 horizontal, 3 vertical, 7 length dimensions, 1 coincident
   with the origin"), and the designer's stepped profile ends **fully constrained with
   no relation added by hand**.
2. *No relation is added that the sketch then calls redundant or that conflicts*: where
   the chain's closing segment, or a segment between two held points, is already held,
   it gets none and nothing is said of it. A profile drawn this way never opens with a
   redundant list.
3. *A click in a relation tool or in Dimension picks what the Select tool picks at that
   place, with the Select tool's reach.* A line that lies on the sketch's axis or under a
   dimension's label can be picked there (v0.33.1 did this for a point under a label:
   find that and use it, do not write a second way).
4. *A click that picks nothing the tool can use says so*, in the status, naming what the
   tool wants: never silence, and the tool stays open. Propose the sentence in the form
   of the tool's own prompt.
5. Nothing stored changes: a sketch saved before this opens as it did (`opens_as_main`,
   `every_tracked_part_round_trips`), and no relation is added to a sketch that is only
   opened or edited elsewhere.

**C. Held by tables generated from lists** (N-103), in the app's tests, built through the
tools as the designer uses them:
- *the chain*: the way each segment is drawn (two clicks; a typed length) by its
  direction (along the horizontal, along the vertical, 1 and 3 degrees off, 30 degrees)
  by where it starts (the origin, a free point, the end of a line, the end of an arc) by
  how the chain ends (open; closed by Return; closed by a click on its first point); the
  designer's seven-step profile and a rectangle typed as four lengths are two rows by
  name. Each cell asserts the relations added, the receipt word for word, the degrees of
  freedom left, and that the redundant list is empty.
- *the click*: each relation tool and Dimension by what lies over the line (nothing; a
  dimension's label; the horizontal axis; the vertical axis; another line on top of it)
  by where on the line the click falls (its middle; 3 px to the side; at an end): what
  is picked, or the sentence. The Select tool at the same place is the oracle.
- **With each repair taken out its table fails**: the counts in the hand-back.

**D. On the hidden window**, by the designer's own steps: the stepped shaft's profile by
typed lengths, the receipt, the degrees of freedom; then Revolve, and the volume
49008.845 (π · 15600).

**E. One step to the side, reported and not necessarily repaired:** a Rectangle and a
Centre Rectangle typed as "60 40" (do they hold their square already?); a chain typed
with an angle if there is such a field; a Slot by two clicks; an arc in a chain; the
same chain in a sketch on a face of a part that is turned (is "horizontal" the sketch's
or the screen's?).

## Evidence

The app's whole test crate (you touch `app/src/sketch_tools` and its neighbours); the
model's whole test crate plain and with `SOLID_SKETCH_COMPARE=1` only if you touched the
model; the demos that draw in a sketch (name them) through `tools/gate/demos.sh`; one
heavy run at a time. **A demo or a test whose expected receipt changes because a chain
now gets its relations is listed in the hand-back, old and new**, for the reviewer. Logs
under your scratch folder, each with its commit at the top; never cut a run's output
with `head`.

## Where

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/tester , on the new branch
  `sketch9` cut from `main` (it is made and checked out for you: `git branch
  --show-current` says `sketch9`).
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/sketch9 (it exists).
- Another engineer has the sketch's solver in work on the branch `exact2a`
  (`crates/model`, the settle of a sketch). Stay out of the solver: if a rule above
  cannot be kept without changing it, stop and say so.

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
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone). **The binary has no `--help`: `solid --help`, a
bare `solid` or any unknown flag opens a real window on the owner's screen. Never start
it in any other form.** Never kill, pkill or TaskStop a running app; never touch a
`solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path. If this session's
permission check refuses a command, do not work round it: list the step as not run and
say what was refused. (The designer noted that `solid-remote`'s `mouse k=click` was often
dropped inside a sketch while `down` and `up` worked: say whether you see that, and
whether it is the remote or the app.)

You commit on your branch only; nothing is changed in the shared checkout
/Users/edwardtan/git/solid-new or under `docs/notes/`. Times from `date`. Honest
reporting: a failure is a failure, a skipped check is skipped, and every figure in the
hand-back comes from a command's own output. The changelog: a section under `## v0.34.2:
repairs (in work, not tagged)` at the top.

About three hours. At forty-five minutes, if the cause of fault 1 is not shown, hand back
"No" with the trace so far.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; the two causes, each in two sentences with file and line; where the one rule of
the chain is; the tables (cells, and how many fail with each repair out); the receipt of
the designer's profile and its degrees of freedom; the sentences for a click that picks
nothing; the "redundant" case, with its steps; each demo or test whose expectation
changed; the step to the side; the suites and the demos with counts from the logs; what
is left.
