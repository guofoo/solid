# By-hand session on Solid `v0.34.2` as tagged (2026-12-08): the designer's thirteenth visit, for the grade

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. `v0.34.2` was tagged today: a release
of repairs, most of them in the way a sketch is drawn and closed, in what the status bar
says of failures, and in the STEP export. It was read many times by reviewers on the hidden
window; a reviewer looks for faults in what was repaired, and a designer finds out whether
the thing can be used. **Nobody has used the tagged build by hand. You are that person, and
the architect grades the release on your report; the pass mark is 90 of 100.** Be hard on
it and be exact: a finding with steps that an engineer can repeat is worth ten impressions,
and "I could not find how to" is a finding. Check your own arithmetic twice before you call
a number wrong. When something lands in a place you did not expect, find out where it
really is before you write it down (measure it, read its panel, look at a picture).

What changed since the twelfth visit (which drew on an earlier build), as the changelog
says it: a click in the Line, the Path, the Centreline and the Slot has one answer, and
what the words beside the pointer (the cue) promise, the click does; Return answers for
the Size field wherever the key focus is; **a chain closed on its first corner is squared
only where that moves nothing unsaid, and a typed length gives way to the close, so a
stepped shaft typed length by length no longer turns into another part at its first
edit**; the status bar says every failure wherever it stands, and a row's notice only in
the receipt of that row's own command; the designer's link and lever go to STEP.

## What you have

- The app, a fixed build that will not change while you work: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester13/data SOLID_LOCK_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester13/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.2/solid-remote N <command>`. `help` lists the commands. The ones you
  need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`,
  `ui type ...` for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window
  points for the view, `key ...`, `resize w= h=`, `grab out=frame.png` (a picture of
  the window; look at your pictures often with the Read tool), `crash` (ends the app at
  once, as a crash would, for the recovery check), `quit`. Read two demo scripts to
  learn how clicks on the sketch, fields, keys, waits and saved files are done:
  /Users/edwardtan/git/solid-new/.worktrees/gate/demos/v0.3.sh and /Users/edwardtan/git/solid-new/.worktrees/gate/demos/v0.34.sh , and the helpers under /Users/edwardtan/git/solid-new/.worktrees/gate/demos/lib/
  (`view_click`, `vxy`, `expect_status`).
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/gate/README.md and, in /Users/edwardtan/git/solid-new/.worktrees/gate/CHANGELOG.md , the
  entry "v0.34.2: repairs (2026-12-08)" (the entry above it, v0.34.3, is empty and not
  yours): its opening paragraphs; the pieces "Lines drawn square stay square, typed or
  clicked, and a Dimension click on nothing says so", "A side drawn square stays square
  after a length is changed" (long: it has the rule of the close, its how-to and its
  known problems; read all of it) and "What the status says of failures follows the
  document after every edit"; and, at the entry's end, "Known problems of the release as
  a whole". Then the entries down to v0.22 for the how-to of each command. Do not read
  source code or docs/ : you are a user.
- Your work folder, the only place you write: /private/tmp/claude-501/s/283008210176/scratchpad/tester13
  In it: `last-visit.md`, the whole report of the twelfth visit, and `old/`, copies of
  the parts that visit saved (the bracket, the shaft, the link, the enclosure, the
  channel and the probes). Pictures go in `pics/`, parts you save in `parts/`. Work on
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
- No network requests, no installs. Never type `patch`, `log`, `ni`, `ns`, `nrb`,
  `nrd`, `myip` or `myip2` in this shell (they are aliases that reach the network).
  Change nothing under /Users/edwardtan/git/ .
- If this session's permission check refuses a command, do not work round it and do not
  try another form of it: write down what was refused and go on.
- Wait for whatever you start in the foreground of your own turn; do not leave anything
  running in the background and end your turn.
- If the architect says "stand still", finish the command you are in and start no app
  until "go on".
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 100 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling)

**1. Three parts you have not built here before, as you would in SolidWorks** (about 35
minutes). Choose them yourself so that between them they need: an outline typed length by
length and closed on its first corner; an outline with arcs; a Revolve; Holes by the
wizard and a radial Hole; a Linear Pattern, a Circular Pattern and a Mirror; Fillets and
Chamfers; a Cut. (For instance: a stepped shaft with a cross hole and a chamfered end; a
flange with a bolt circle and a mirrored rib; a bracket with a slot and rounded corners.)
For each: work the volume by hand first and write the figure down; build it; compare the
volume shown with your hand figure to every digit shown; write what stopped you, however
briefly. For every command that makes a row, read the status bar at once: does it say
what was made, and a count where there is one, once?

**2. Change them hard** (about 15 minutes). On each: change two typed lengths; suppress a
feature that others stand on and bring it back; delete one feature that others stand on
(read what the bar says would fail, and whether that is what fails); Undo back. After
each step: is every failure named in the status bar and marked in the tree, is anything
said that is no longer true, and is the volume your hand figure? Save each, quit, reopen:
the same numbers to the last digit shown; save again without an edit and compare the two
files byte for byte (`cmp`).

**3. The close of a chain** (about 15 minutes). By the Line tool: a rectangle typed 20,
10, 20 and closed by Return on the first corner, and the same closed by a click; an L
(60, 8, 52, 32, 8) closed either way; the changelog's own stepped shaft (10, 30, 5, 40,
3, 25, 12, then the close) and its first edit (Length 1 from 10 to 12), then Revolve
about the Horizontal axis: is the volume pi x 20780 = 65282.30? A chain with one side
drawn a degree out of square, and one a hair out (typed 20.001 where 20 closes it). Each
time: what the cue says before the close, what the receipt says after, what the sketch
holds (read its relations and dimensions), and whether any corner is somewhere other than
where you put it without a word. Then the known problem the piece lists last (a last side
typed with Alt, within a fraction of a pixel of square): is it true as written, and can
you meet it without trying?

**4. Failures and what the status bar says** (about 10 minutes). On `old/o-bracket.solid`
(copy it): Sketch 1's Length 1 from 50 to 60 (the twelfth visit's finding 5; listed as
known, not repaired: true as written?). Then on a part of your own: make two parts fail
in one edit; with a failure standing, select another row, rename a row, open and close a
sketch: is the failure still said each time, and is a row's notice (a count such as "4 of
5 holes cut") said only when that row's own command has just run?

**5. The twelfth visit's findings** (about 10 minutes). From `last-visit.md`, its list of
findings 1 to 11: each in one line: repaired, not repaired (and is it in the changelog's
known lists, in words that are true?), or changed.

**6. The claims** (about 10 minutes). For the entry's opening paragraphs, each known
problem of "Known problems of the release as a whole", and each known problem of "A side
drawn square stays square after a length is changed": true as written, not true, or not
tried; for "not true", the steps.

**7. Five minutes of trying to confuse it**, in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, a sentence is false, something fails
or hangs, or work is lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything the entry lists as known (read those
lists before you start); an Extrude from a base-plane sketch over a part makes a new part
(a Union joins them); redrawing a line, or changing a dimension, that later features
stand on can make rows fail with "has split" or "is gone" (its repair is the next
release's first piece).

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is
lost if you are stopped; if the write is refused, keep notes in `notes.md` and put the
whole report in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user build a part on this build without a
  guide, yes or no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- Per part of step 1: finished or not, the hand figure and the figure shown, what stopped
  you, in a few lines. Steps 2 to 4, case by case: "holds" or the finding.
- **Findings of kinds (b) and (c), worst first**, each with: what you did (exact steps an
  engineer can repeat, and the saved file that shows it), what happened, what should
  have, the picture that shows it. Mark any that loses work, silently gives a wrong part
  or a wrong number, or says something false.
- The twelfth visit's findings, one line each; the table of claims from step 6.
- **The ranked list: what I reached for and did not find**, most costly first.
- Three marks, each with a sentence of why: of 25, "it does what it says"; of 25, "it
  tells the truth"; of 20, "a person who knows SolidWorks can use it without a guide".
  For comparison, the eleventh visit (on v0.34.1) gave 22, 21 and 13.

Your final message: a digest of at most 350 words (the first line, the times, the
findings worst first in a line each with their files, the three marks, what you did not
do), and the path of `report.md`.
