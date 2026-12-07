# By-hand session on Solid, `main` on the way to v0.34.2 (2026-12-06, evening): the designer's twelfth visit, on sketching

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. This afternoon the way a sketch is
drawn was changed more than in any version before it, and nobody has drawn with it as a
designer would. What changed, as its changelog says it: a size typed in the field is the
size whichever act follows (a click or Return); lines drawn square stay square, typed or
clicked; the words beside the pointer (the cue) say what the next click will do and what
the point will be tied to; a click that would place nothing says so; a segment's receipt
says what it made (how many horizontals, verticals, lengths); and what two relations put
at one place is stored as one number, so a part saved and opened again is the same part
to the last digit. It was read seven times by a reviewer on the hidden window; a reviewer
looks for faults in what was repaired, and a designer finds out whether the thing can be
used. You are that person. The architect grades the product on your report, and the pass
mark is 90 of 100. Be hard on it and be exact: a finding with steps that an engineer can
repeat is worth ten impressions, and "I could not find how to" is a finding. Check your
own arithmetic twice before you call a number wrong. When something lands in a place you
did not expect, find out where it really is before you write it down (measure it, read
its panel, look at a picture).

## What you have

- The app, a fixed build that will not change while you work: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang (and see the known cost below).
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data SOLID_LOCK_DIR=<your work folder>/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a/solid-remote N <command>`. `help` lists the commands. The ones you
  need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`, `ui type ...`
  for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window points for the
  view, `key ...`, `resize w= h=`, `grab out=frame.png` (a picture of the window; look at
  your pictures often with the Read tool), `crash` (ends the app at once, as a crash
  would, for the recovery check), `quit`. Read two demo scripts to learn how clicks on
  the sketch, fields, keys, waits and saved files are done:
  /Users/edwardtan/git/solid-new/.worktrees/gate/demos/v0.3.sh and /Users/edwardtan/git/solid-new/.worktrees/gate/demos/v0.34.sh , and the helpers under /Users/edwardtan/git/solid-new/.worktrees/gate/demos/lib/ (`view_click`,
  `vxy`, `expect_status`).
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/gate/README.md and, in /Users/edwardtan/git/solid-new/.worktrees/gate/CHANGELOG.md , the top
  entry ("v0.34.2: repairs (in work, not tagged)"): its sections "Lines drawn square stay
  square, typed or clicked, and a Dimension click on nothing says so" (long: it has the
  how-to and its known problems; read all of it) and "What the relations make one is
  stored as one"; then the entries down to v0.22 for the how-to of each command. Do not
  read source code or docs/ : you are a user.
- Your work folder, the only place you write: /private/tmp/claude-501/s/283008210176/scratchpad/tester12
  In it: `last-visit.md`, the whole report of this morning's visit, and `old/`, copies of
  the parts that visit saved (the hinge, the shaft, the link, the enclosure and the
  probes) and `channel-staircase-head.solid` (a channel with a staircase of 20 segments
  in its second sketch). Pictures go in `pics/`, parts you save in `parts/`. Work on
  copies you make in `parts/`, never on the files in `old/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Export only from the command line: `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid`.
- Stop every app you start with `solid-remote N quit` (or `crash`, for the recovery check
  only) and confirm with pgrep that it has gone. Never use kill or pkill. Leave no process
  behind. If the window asks Save, Do Not Save or Cancel on the way out, answer it. Another
  `solid` process on this machine is not yours: never touch it.
- No network requests, no installs. Never type `patch`, `log`, `ni`, `ns`, `nrb`, `nrd` or
  `myip` in this shell (they are aliases that reach the network). Change nothing under
  /Users/edwardtan/git/ .
- If this session's permission check refuses a command, do not work round it and do not
  try another form of it: write down what was refused and go on.
- Wait for whatever you start in the foreground of your own turn; do not leave anything
  running in the background and end your turn.
- If the architect says "stand still", finish the command you are in and start no app
  until "go on".
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 90 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling)

**1. Draw as you would in SolidWorks, and read what the window says while you do** (about
30 minutes). For every profile: work its area by hand first; after Finish read the
sketch's relations and dimensions; Extrude it and compare the volume with your hand
figure to every digit shown.
- *An L bracket's profile* by the Line tool, every length typed (60, 8, 52, 32, 8, 40),
  closing on the first corner: type a length and click in the direction; type a length
  and press Return; type a length and an angle. What does the cue say before each act,
  and does the act do it? Is every corner square without your adding a relation? What
  does each segment's receipt say it made, and is that what the sketch holds?
- *The same profile by clicks alone*, on the grid and off it, with corners a degree or
  two out of square: which are made square, which are not, and does the cue tell you
  which before you click?
- *A channel (a U) with twelve or more segments*, half typed and half clicked, with one
  wall at 5 degrees: does anything you typed change when you close it? Dimension it
  fully: does the window say when it is fully defined, and is it?
- *A slotted plate*: Rectangle and Centre Rectangle with typed sizes, a Slot and two
  Circles with typed sizes, placed by clicks on what is there (a corner, a midpoint, the
  origin, a line): each time, what the cue says the point will be tied to, and what it is
  tied to after (drag it; change a dimension: does it follow?).
- *The acts between*: a double click to end a chain; Escape with a size in the field,
  and with none; a click where the pointer already is ("places nothing": is that ever
  said when a click would have done something you wanted, and can you always tell how
  to go on?); Alt for a free point; Backspace; Undo and Redo in a chain; the window made
  larger or the view turned or zoomed while a chain is open, then a click without moving
  the pointer.
- *Tangent arcs and what follows a line*: an outline of lines and arcs (a link's outline:
  two arcs of radius 12 and 8, 80 apart, joined by tangent lines), as you would draw it.

**2. Change what you drew, hard** (about 15 minutes). On each of the four: change two
typed lengths and one angle; drag a corner; delete one line and draw it again; add a
fillet to a sketch corner if the app has one. Does what was square stay square, what was
tied stay tied, and is the volume your hand figure? Save each, quit, reopen: the same
relations, the same numbers to the last digit shown; save again without an edit and
compare the two files byte for byte (`cmp`).

**3. Parts from this morning, opened on this build** (about 10 minutes). For each of
`old/hinge-built.solid`, `old/shaft-built.solid`, `old/link-r2.solid`, `old/enc.solid`
and three more of your choice: open a copy; does any row fail that the morning's report
says built; is the volume the morning's figure to the last digit shown; Save without an
edit: does the window say anything, and does the part read the same after a reopen?
Then edit one sketch dimension in each and take it back: the same volume again?

**4. A heavy sketch** (about 10 minutes). `old/channel-staircase-head.solid`: open a
copy, edit its second sketch: add four segments to it with typed lengths and close or
end the chain. **Known and listed: closing a long chain in this sketch takes about
twenty seconds on this build, with the window still answering.** What does the window
show while it works; can you tell it is working; can you go on or cancel; is the result
right? Time it by `date` before and after the status changes.

**5. This morning's findings that touch a sketch** (about 5 minutes). From
`last-visit.md`: each finding about drawing, dimensioning, relations or the words of a
sketch, in one line: repaired, not repaired (and is it in the known list, in words that
are true?), or changed.

**6. The claims** (about 10 minutes). For each bullet and each known problem of the
section "Lines drawn square stay square, typed or clicked, and a Dimension click on
nothing says so": works, does not, or not tried; true as written, or not; for "does
not", the steps.

**7. Ten minutes of trying to confuse it** in a sketch, in whatever way your experience
suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does: for a sketch, think of the on-screen numeric input, inferencing lines, automatic
relations, Smart Dimension, the status of "Fully Defined", Convert Entities, Trim, Offset,
Mirror Entities, construction lines);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, a sentence is false, something fails
or hangs, or work is lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything listed under the known problems of
the two sections named above (read those lists before you start); an Extrude from a
base-plane sketch over a part makes a new part (a Union joins them); redrawing a line
that later features stand on can make rows fail with "has split" or "is gone" (in work).

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is
lost if you are stopped; if the write is refused, keep notes in `notes.md` and put the
whole report in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user draw a sketch on this build without a
  guide, yes or no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- Per profile of step 1: finished or not, the hand figure and the figure shown, what the
  cue and the receipts said against what was made, in a few lines.
- Steps 2 to 4, case by case: "holds" or the finding.
- **Findings of kinds (b) and (c), worst first**, each with: what you did (exact steps an
  engineer can repeat, and the saved file that shows it), what happened, what should
  have, the picture that shows it. Mark any that loses work, silently gives a wrong part
  or a wrong number, or says something false.
- The morning's sketch findings, one line each; the table of claims from step 6.
- **The ranked list: what I reached for and did not find**, most costly first.
- Three marks, each with a sentence of why: of 25, "it does what it says" (for
  sketching); of 25, "it tells the truth"; of 20, "a person who knows SolidWorks can use
  it without a guide".

Your final message: a digest of at most 350 words (the first line, the times, the
findings worst first in a line each with their files, the three marks, what you did not
do), and the path of `report.md`.
