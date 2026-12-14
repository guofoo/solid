# By-hand session on Solid, today's `main` before it is tagged `v0.34.5` (2026-12-14): the designer's sixteenth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. `v0.34.5`, a release of repairs, is cut
today from what is merged: eight pieces, each read by a reviewer on its own branch.
**Nobody has used them together, and nobody has used them as a designer would. You are that
person, before the tag.** A reviewer looks for faults in what was repaired; a designer finds
out whether the thing can be used. Be hard on it and be exact: a finding with steps an
engineer can repeat is worth ten impressions, and "I could not find how to" is a finding.
Check your own arithmetic twice before you call a number wrong. When something lands in a
place you did not expect, find out where it really is before you write it down (measure it,
read its panel, read the saved file, look at a picture).

The pieces, as the changelog's entry "v0.34.5 (in work, untagged)" heads them:
1. **"Release Reference keeps the size you see"**: once the check of the part's edges has
   finished, releasing or replacing a converted edge keeps its place and the dimension
   shown on it, and Properties gives the rebuilt body's volume and area.
2. **"Chamfer reaches the curved wall"**: a Chamfer on an edge that ends at a wall made by
   a Loft between two circles or by revolving an arc is an exact body, its bevel following
   the wall.
3. **"Which edge a failed Fillet or Chamfer names"**: where the face is too narrow beside
   two picked edges by the same amount, the failure names the one picked first, every time.
4. **"The status bar uses the room it has"**: up to three lines at once; after Finish
   Sketch what you drew first and the readout about constraints beside or below it; a
   shortened readout ends after a whole word or number with "…".
5. **"Saving with a tool in hand"**: Save keeps the tool, its picks and its form, enters a
   typed value, and the bar says what the file holds and what it does not.
6. **"Sketch on Face takes the face or plane clicked after its press"** (the fifteenth
   visit's third finding), and under it: a Fillet or a Chamfer typed too large for its face
   shows the same answer typed or opened from the saved file.
7. **"Sentences on the window that are cut off, and sentences that say the wrong thing"**:
   a list of small ones (a rename's receipt, a repeat's count of copies, a typed circle's
   receipt, and more).
8. **"A sketch says when the edge its line stands on has changed"**: on its row, in its
   panel and in the bar, with the way to keep it; and Properties says "updating..." until a
   sketch that follows the part has been checked.

## What you have

- The app, a fixed build of today's `main` that will not change while you work:
  /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-97d76b93/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester16/data SOLID_LOCK_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester16/locks /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-97d76b93/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-97d76b93/solid-remote N <command>`. `help` lists the commands. The ones
  you need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`,
  `ui type ...` for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window
  points for the view, `key ...`, `resize w= h=`, `grab out=frame.png` (a picture of
  the window; look at your pictures often with the Read tool), `crash` (ends the app at
  once, as a crash would, for the recovery check), `quit`. Read two demo scripts to
  learn how clicks on the sketch, fields, keys, waits and saved files are done:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester16/build/demos/v0.3.sh and /private/tmp/claude-501/s/283008210176/scratchpad/tester16/build/demos/v0.34.sh , and the helpers under
  /private/tmp/claude-501/s/283008210176/scratchpad/tester16/build/demos/lib/ (`view_click`, `vxy`, `expect_status`).
- What a user would read, for THIS build: /private/tmp/claude-501/s/283008210176/scratchpad/tester16/build/README.md and, in
  /private/tmp/claude-501/s/283008210176/scratchpad/tester16/build/CHANGELOG.md , the entry "v0.34.5 (in work, untagged)", all of it: each piece
  has its how-to, its examples by figures and its known problems. Then the entries down to
  v0.22 for the how-to of each command, as you need them. Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester16
  In it: `last-visit.md`, the whole report of the fifteenth visit (on the build that
  became v0.34.4), and `old/`: copies of the parts that visit saved, and two parts the
  entry's examples use: `marked.solid` (pieces 1 and 8: the line that grows from 45 to
  100 mm) and `driven-0.solid` (piece 8). If one does not open, say so and go on.
  Pictures go in `pics/`, parts you save in `parts/`. Work on copies you make in `parts/`,
  never on the files in `old/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Export only from the command line, the output first:
  `solid --export-stl out.stl part.solid` and `solid --export-step out.step part.solid`.
- Stop every app you start with `solid-remote N quit` (or `crash`, for the recovery check
  only) and confirm with pgrep that it has gone. Never use kill or pkill. Leave no process
  behind. If the window asks Save, Do Not Save or Cancel on the way out, answer it.
  **Another `solid` process on this machine (the owner has a window of their own open) is
  not yours: never touch it, and never send it a remote command.**
- No network requests, no installs. Never type `patch`, `log`, `ni`, `ns`, `nrb`,
  `nrd`, `myip` or `myip2` in this shell (they are aliases that reach the network).
  Change nothing under /Users/edwardtan/git/ .
- Do not use any tool that looks at or drives the owner's screen, mouse or keyboard.
- If this session's permission check refuses a command, do not work round it and do not
  try another form of it: write down what was refused and go on.
- Wait for whatever you start in the foreground of your own turn; do not leave anything
  running in the background and end your turn.
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 115 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling; **120 minutes after your start by `date` you stop wherever you are and report**)

**1. Two parts you have not built here before, as you would in SolidWorks** (about 25
minutes). Choose them so that between them they need: a sketch on a face begun by
pressing Sketch on Face first and then clicking the face (piece 6); a line of that sketch
that follows an edge of the part (Convert) and carries a dimension; a Cut or a Hole; a
Linear or a Circular Pattern; Fillets or Chamfers; and a Save in the middle of a tool
(piece 5). For each: work the volume by hand first and write the figure down; build it;
compare the volume shown with your hand figure to every digit shown; write what stopped
you. For every command that makes a row, read the status bar at once: does it say what
was made, once, and is the sentence whole (piece 4)?

**2. Release Reference** (about 12 minutes; piece 1). On a copy of `old/marked.solid`, the
entry's own example by its figures: make the edge grow from 45 to 100 mm as the entry
says, Edit Sketch, wait until the support check has finished, release the converted
edge: does the line stay 100 mm, and does Properties give the volume and the area the
entry gives? The same with Replace Reference. Undo and Redo; Save, reopen. Then on a
part of your own from step 1. Then, briefly, each line under "Still open in Edit Sketch
while the part's edges are being checked": true as written? (They are known: one line
each, no more.)

**3. The status bar** (about 12 minutes; piece 4). With the window at three widths
(`resize` to about 1320, 1000 and 760 wide): Save to a long path (make deep folders with
long names under `parts/`), a long rename, a pattern whose copies miss the part, Finish
Sketch on a sketch with many degrees of freedom, Edges with the pointer moved off the
part. Take a picture each time and read the bar on the picture: does it use the lines it
has at once, without the window being widened and narrowed? Does any sentence end in the
middle of a word or of a number? Is anything hidden that the entry says is shown? Each
line under its "Still open": true as written?

**4. Saving with a tool in hand** (about 12 minutes; piece 5). The entry's seven numbered
points, one by one, each with at least two tools (a Linear Pattern in hand, Edges open on
a Fillet, a Hole, a Line chain, a Path): what the bar says, in order; whether the tool,
its picks and its form are as they were; whether the file on disk holds what the bar
says it holds (`cmp` against a save made after finishing the tool). A typed value and
Save; text that is not a number and Save. Each paragraph under its "Still open": true as
written?

**5. Sketch on Face, and a finish typed too large** (about 8 minutes; piece 6). Press
Sketch on Face with nothing selected and click: a flat face; a reference plane; a round
face; empty space; then Escape. With a face selected first. What does each say, and is
it true? Then a Fillet typed just over the width of its face (the entry's 5.5 mm on a
5 mm face, on a part of your own): what the window shows after typing, and what it shows
when the saved file is opened: the same, word for word?

**6. Which edge a failure names** (about 8 minutes; piece 3). A block 140 x 40 x 70.
Fillet the two edges that bound a 70 mm wide face, at 35.5 mm: the failure should name
the edge you picked first. Delete the Fillet and pick them in the other order: does it
name the other? Save, reopen, Rebuild, Undo and Redo: the same edge named every time? The
same with a Chamfer.

**7. A Chamfer at a curved wall** (about 10 minutes; piece 2). Build one of the entry's two
cases as far as you can: a block cut by a Loft between two circles of different
diameters, or a body with a wall made by revolving an arc; then a Chamfer on an edge that
ends at that wall. Is the body exact (no "about" in Properties), and does the bevel
follow the wall on a picture? Each line under its "Still open": true as written? If you
cannot build the case in ten minutes, say what stopped you and go on.

**8. A sketch whose edge has changed** (about 10 minutes; piece 8). On a copy of
`old/driven-0.solid`, the entry's example by its figures (the row, the panel and the bar;
11700 and 18000 mm3). Follow the door the sentence names (Edit Sketch, click its line,
Replace Reference, click the edge): does it do what it promises? Then on a part of your
own: an edge that gets longer under a sketch's line, and an edge that a Cut splits. While
the part is rebuilt, what does Properties say of the sketch ("updating..."), and what
after?

**9. Small sentences** (about 5 minutes; piece 7). Four of the entry's list, of your
choice, by their words: for example a rename's receipt by Return, Tab and a click on
another row; a pattern's count of copies; a typed circle's receipt at the origin and on a
face.

**10. The fifteenth visit's findings** (about 5 minutes). From `last-visit.md`, each in
one line: repaired, not repaired (and is it listed in the entry in words that are true?),
or changed.

**11. Five minutes of trying to confuse it**, with the pieces together: Save with Edges
open on a Fillet whose failure names an edge; Release Reference, then Undo, then Save
with a Line chain open; Sketch on Face pressed while a part is still being rebuilt; Save,
quit, reopen, and save again without an edit (`cmp` the two files).

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, a sentence is false, something fails
or hangs, or work is lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything the entry lists as known, still open,
still silent or left (read those lists before you start); an Extrude from a base-plane
sketch over a part makes a new part (a Union joins them); an edit made in Edit Sketch
before the part's edges have been checked can take an old figure (the entry's seven
lines; its repair is the next version's); a Fillet's or a Chamfer's pick does not say how
far the tangent chain carries it (the fifteenth visit's first finding; the next
version's).

## What to hand back

The Write tool may refuse you files: keep your notes as you go with the shell
(`cat >> /private/tmp/claude-501/s/283008210176/scratchpad/tester16/notes.md <<'X' ... X`),
so that nothing is lost if you are stopped, and **your final message is the report**, at
most 650 words:
- First line: one sentence: can a SolidWorks user build a part on this build without a
  guide, yes or no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- **Is there anything that should stop the tag today?** A loss of work, a wrong part or
  number given silently, a crash or a hang on an ordinary path, or a step back from what
  the fifteenth visit found to hold. Yes with the steps, or no.
- Per part of step 1: finished or not, the hand figure and the figure shown, what stopped
  you. Steps 2 to 9, case by case: "holds" or the finding.
- **Findings of kinds (b) and (c), worst first**, each with: the exact steps, the saved
  file that shows it, what happened, what should have. Mark any that loses work, silently
  gives a wrong part or a wrong number, or says something false.
- The fifteenth visit's findings, one line each.
- What you reached for and did not find, most costly first, in a few lines.
- Three marks, each with a sentence of why: of 25, "it does what it says"; of 25, "it
  tells the truth"; of 20, "a person who knows SolidWorks can use it without a guide".
  For comparison, the fifteenth visit gave the marks at the end of `last-visit.md`.
- What you did not do. That no app of yours is left running (pgrep), and the path of
  `notes.md`.
