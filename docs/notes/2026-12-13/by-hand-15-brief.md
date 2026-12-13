# By-hand session on Solid, today's `main` before it is tagged `v0.34.4` (2026-12-13): the designer's fifteenth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. `v0.34.4`, a release of repairs, is cut
today from what is merged: four pieces, each read by a reviewer on its own branch.
**Nobody has used them together, and nobody has used them as a designer would. You are that
person, before the tag.** A reviewer looks for faults in what was repaired; a designer finds
out whether the thing can be used. Be hard on it and be exact: a finding with steps an
engineer can repeat is worth ten impressions, and "I could not find how to" is a finding.
Check your own arithmetic twice before you call a number wrong. When something lands in a
place you did not expect, find out where it really is before you write it down (measure it,
read its panel, read the saved file, look at a picture).

The pieces, as the changelog's entry "v0.34.4 (in work, untagged)" heads them:
1. **"Closing a chain in a busy sketch"**: closing a Line chain, or ending one with Finish
   Sketch, a row, a feature or Save, in a sketch that already holds many curves, no longer
   holds the window: it says "Solving sketch", takes what you press meanwhile, and answers
   each press in order after it says what the close did.
2. **"Arc in a Line chain"**: Arc pressed after a side takes one click and is tangent to
   that side. (The thirteenth visit's finding.)
3. **"A Mirror or a Pattern whose seed is switched off says why it makes nothing"**: on its
   row, in its panel and in the receipt of the suppression. (The thirteenth visit's.)
4. **"A click on a piece of an edge that has split"**: in a Fillet's or a Chamfer's Edges,
   after a Cut has split an edge that was picked: a click on a lit edge takes it out, a
   click on an unlit edge adds it or is refused with its reason, and any other edge whose
   light changes with the click is named in the receipt. (The fourteenth visit's first
   finding, the step back it found: one piece clicked, both rounded.)

## What you have

- The app, a fixed build of today's `main` that will not change while you work:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-d236c6bb/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester15/data SOLID_LOCK_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester15/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-d236c6bb/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-d236c6bb/solid-remote N <command>`. `help` lists the commands. The ones
  you need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`,
  `ui type ...` for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window
  points for the view, `key ...`, `resize w= h=`, `grab out=frame.png` (a picture of
  the window; look at your pictures often with the Read tool), `crash` (ends the app at
  once, as a crash would, for the recovery check), `quit`. Read two demo scripts to
  learn how clicks on the sketch, fields, keys, waits and saved files are done:
  /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/v0.3.sh and /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/v0.34.sh , and the helpers under
  /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/lib/ (`view_click`, `vxy`, `expect_status`).
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/reviewA/README.md and, in
  /Users/edwardtan/git/solid-new/.worktrees/reviewA/CHANGELOG.md , the entry "v0.34.4 (in work, untagged)", all of it: each piece
  has its how-to, its examples by figures and its known problems. Then the entries down to
  v0.22 for the how-to of each command, as you need them. Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester15
  In it: `last-visit.md`, the whole report of the fourteenth visit (on the build that
  became v0.34.3), and `old/`: copies of the parts that visit saved, and two busy sketches
  a reviewer used for piece 1, `busy-63-arcs.solid` and `busy-32-linked.solid` (if one
  does not open, say so and draw a busy sketch of your own: 40 or more curves in one
  sketch, joined end to end).
  Pictures go in `pics/`, parts you save in `parts/`. Work on copies you make in `parts/`,
  never on the files in `old/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Export only from the command line: `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid`.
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

## What to do, in this order (about 85 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling; **85 minutes after your start by `date` you stop wherever you are and report**)

**1. Two parts you have not built here before, as you would in SolidWorks** (about 25
minutes). Choose them so that between them they need: an outline of lines **and tangent
arcs** drawn in one chain and closed on its first corner (piece 2: a slot, a link, a
rounded lug); a Cut or a Hole; a Linear or a Circular Pattern and a Mirror; Fillets or
Chamfers on edges that a later Cut will split (piece 4). For each: work the volume by
hand first and write the figure down; build it; compare the volume shown with your hand
figure to every digit shown; write what stopped you. For every command that makes a row,
read the status bar at once: does it say what was made, once?

**2. A busy sketch** (about 15 minutes; piece 1). On copies of `old/busy-63-arcs.solid` and
`old/busy-32-linked.solid`: Edit Sketch 1, draw a Line chain or a Path of four or five
sides and end it each of these ways: close it on its first corner; Finish Sketch; a click
on another row of the tree; Extrude or Hole; Save. Each time, while the bar says "Solving
sketch", press one more thing (a row, Undo, F, W, Save, a typed size and Return). What
does the bar say when the answer comes: what the close did, once, and then an answer to
each thing you pressed, in the order you pressed them? Is anything you typed lost without
a word? Is the saved file what the same presses made slowly, one after another, give
(`cmp`)? Did the window ever stop answering (a `ui find` that takes more than a few
seconds while it says "Solving sketch")? Then the same in a small sketch of your own: is
anything slower or wordier than it was (the changelog says where it can briefly show
"Solving sketch" for a quick close)?

**3. Arc in a chain** (about 10 minutes; piece 2). The entry's own examples, word for word,
by their figures: the line to (30, 0) and the arc to (30, 20); the clicked link (four
Tangents, Length 1 to 70 and Radius 1 to 12, 21323.893 mm³); the typed link (25068.583);
an end straight ahead or behind; the near-tangent refusal by its two figures. Each line
under its "Still open": true as written? Undo and Redo across a chain with two arcs.

**4. A seed switched off** (about 10 minutes; piece 3). On your own parts and on a copy of
one of the old ones: suppress the Hole or the Cut that a Pattern or a Mirror repeats.
The row's mark, the panel's sentence and the receipt: each there, once, and true? Enable
it again; Undo and Redo; roll back above and below; a Mirror of a Pattern of a Hole with
the Hole off, then with the Pattern off. Is the volume your hand figure at each step?

**5. A split edge** (about 15 minutes; piece 4). First the fourteenth visit's own finding,
by its steps, on a copy of its part (its report is `last-visit.md`, its files are in
`old/`): after a Cut splits an edge that a Fillet was picked on, open Edges on the Fillet
and click one of the two pieces. Is exactly that piece rounded after Return (that visit's
figures: 36132.843 mm3 for the one piece, 36105.889 for both)? Then, on that part and on
your own of step 1, every click you can think of in Edges: a lit piece (is it dark
afterwards?); an unlit one (lit afterwards, or refused with a reason that is true?); Take
Away Lost; a piece put back. Each time read the panel's count and length, the hint, and
the receipt: is each true of what is lit on the screen (look at a picture), and is every
other edge whose light changed named? Escape (nothing changed: `cmp` the saved file);
Return, then Undo and Redo. Is the volume your hand figure after each Return? Then the
entry's examples by their figures, and each line under its known problems: true as
written?

**6. The fourteenth visit's findings** (about 5 minutes). From `last-visit.md`, each in one
line: repaired, not repaired (and is it listed in the entry in words that are true?), or
changed.

**7. Five minutes of trying to confuse it**, with the pieces together: a chain with a
tangent arc closed in the busy sketch while you press Save; a Mirror whose seed is off on
a part whose Fillet has lost an edge; Undo and Redo across each; Save, quit, reopen, and
save again without an edit (`cmp` the two files).

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, a sentence is false, something fails
or hangs, or work is lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything the entry lists as known, still open
or left (read those lists before you start); an Extrude from a base-plane sketch over a
part makes a new part (a Union joins them); a row's notice is cut at the end of the
status bar and after two lines in its panel (its repair is the next version's).

## What to hand back

The Write tool may refuse you files: keep your notes as you go with the shell
(`cat >> /private/tmp/claude-501/s/283008210176/scratchpad/tester15/notes.md <<'X' ... X`),
so that nothing is lost if you are stopped, and **your final message is the report**, at
most 600 words:
- First line: one sentence: can a SolidWorks user build a part on this build without a
  guide, yes or no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- **Is there anything that should stop the tag today?** A loss of work, a wrong part or
  number given silently, a crash or a hang on an ordinary path, or a step back from what
  the fourteenth visit found to hold. Yes with the steps, or no.
- Per part of step 1: finished or not, the hand figure and the figure shown, what stopped
  you. Steps 2 to 5, case by case: "holds" or the finding.
- **Findings of kinds (b) and (c), worst first**, each with: the exact steps, the saved
  file that shows it, what happened, what should have. Mark any that loses work, silently
  gives a wrong part or a wrong number, or says something false.
- The fourteenth visit's findings, one line each.
- What you reached for and did not find, most costly first, in a few lines.
- Three marks, each with a sentence of why: of 25, "it does what it says"; of 25, "it
  tells the truth"; of 20, "a person who knows SolidWorks can use it without a guide".
  For comparison, the fourteenth visit gave the marks at the end of `last-visit.md`.
- What you did not do. That no app of yours is left running (pgrep), and the path of
  `notes.md`.
