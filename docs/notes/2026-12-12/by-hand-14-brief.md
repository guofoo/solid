# By-hand session on Solid, today's `main` before it is tagged `v0.34.3` (2026-12-12): the designer's fourteenth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. `v0.34.3`, a release of repairs, is cut
this afternoon from what is merged: four pieces, each read by a reviewer on its own branch.
**Nobody has used the four together, and nobody has used them as a designer would. You are
that person, before the tag.** A reviewer looks for faults in what was repaired; a designer
finds out whether the thing can be used. Be hard on it and be exact: a finding with steps
an engineer can repeat is worth ten impressions, and "I could not find how to" is a
finding. Check your own arithmetic twice before you call a number wrong. When something
lands in a place you did not expect, find out where it really is before you write it down
(measure it, read its panel, read the saved file, look at a picture).

The four pieces, as the changelog's entry "v0.34.3: repairs (in work, not tagged)" heads
them:
1. **"An edge that is on the screen is found again"**: a sketch or a Fillet no longer calls
   an edge of the part "gone" when it is there; an end of an edge that no longer holds is
   said on its row, in the Edges panel and in the status; Delete's question names what
   will fail. (The thirteenth visit's finding 4, the tenth's worst.)
2. **"The properties panel, edge picks and sketch feedback"**: small ones of the eleventh
   and twelfth visits.
3. **"Closing a sketch keeps the corners where you drew them"**: when Line or Path closes
   on its first corner no corner moves by an amount that shows at three decimals unsaid,
   and a typed length gives way to the closing direction only where nothing connected to
   the chain can change it.
4. **"Joining a typed Line to a point"**: an end typed as length and angle that lands on
   an existing sketch point is joined to it (the thirteenth visit's finding 2).

## What you have

- The app, a fixed build of today's `main` that will not change while you work:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-2f9648c6/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester14/data SOLID_LOCK_DIR=/private/tmp/claude-501/s/283008210176/scratchpad/tester14/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-2f9648c6/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-2f9648c6/solid-remote N <command>`. `help` lists the commands. The ones you
  need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`,
  `ui type ...` for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window
  points for the view, `key ...`, `resize w= h=`, `grab out=frame.png` (a picture of
  the window; look at your pictures often with the Read tool), `crash` (ends the app at
  once, as a crash would, for the recovery check), `quit`. Read two demo scripts to
  learn how clicks on the sketch, fields, keys, waits and saved files are done:
  /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/v0.3.sh and /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/v0.34.sh , and the helpers under /Users/edwardtan/git/solid-new/.worktrees/reviewA/demos/lib/
  (`view_click`, `vxy`, `expect_status`).
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/reviewA/README.md and, in /Users/edwardtan/git/solid-new/.worktrees/reviewA/CHANGELOG.md ,
  the entry "v0.34.3: repairs (in work, not tagged)", all of it: each of the four pieces
  has its how-to, its examples by figures and its known problems. Then the entries down to
  v0.22 for the how-to of each command, as you need them. Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write: /private/tmp/claude-501/s/283008210176/scratchpad/tester14
  In it: `last-visit.md`, the whole report of the thirteenth visit (on v0.34.2), and
  `old/`, copies of the parts that visit saved (the shaft, the flange, the link, the
  bracket and the probes). Pictures go in `pics/`, parts you save in `parts/`. Work on
  copies you make in `parts/`, never on the files in `old/`.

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

## What to do, in this order (about 85 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling; **at 13:45 by `date` you stop wherever you are and report**)

**1. Two parts you have not built here before, as you would in SolidWorks** (about 25
minutes). Choose them so that between them they need: an outline typed length by length
and closed on its first corner; **an outline whose last side is typed as length and angle
onto a corner that is already there** (piece 4); a Cut or a Hole; a Linear or a Circular
Pattern; Fillets and Chamfers on edges that a later change of a sketch will move (piece
1). For each: work the volume by hand first and write the figure down; build it; compare
the volume shown with your hand figure to every digit shown; write what stopped you. For
every command that makes a row, read the status bar at once: does it say what was made,
once?

**2. An edge that is still there** (about 15 minutes). On a copy of `old/o-bracket.solid`:
Sketch 1's Length 1 from 50 to 60, the thirteenth visit's finding 4 ("Sketch 4: Extrude 1
edge (Line 4 / Line 5) is gone" with the corner on the screen): what is said now, and is
it true? Then on your own parts: change a sketch so that an edge with a Fillet or a
Chamfer on it gets longer, shorter, split by a new Cut, and merged again by deleting the
Cut. Each time: is the edge found; if an end of it no longer holds, is that said on the
row, in the Edges panel and in the status bar, each sentence once and in words that are
true of what you see; is the volume your hand figure? Delete a row that others stand on:
does the question name every row that then fails, and none that does not?

**3. The close of a chain** (about 15 minutes). The cases the thirteenth visit found to
hold, again (a rectangle typed 20, 10, 20 closed by Return and by click; the L of 60, 8,
52, 32, 8; the changelog's stepped shaft and its first edit; a side a degree out; a hair
out at 20.001): do they still hold, corner by corner in the saved file? Then piece 3's
own examples, word for word as its entry gives them, the one headed AK-3 first. Then a
chain that starts on a corner of an outline already in the sketch and closes: does any
corner of either outline move at three decimals without a word? Read piece 3's known
problem about time in a big sketch and say only whether you met a wait in ordinary use.

**4. The join** (about 10 minutes). Piece 4's example, word for word (the receipt, 3000
mm3, the legs typed instead, Length 1 to 35 and the diagonal at 40.311); an end that
misses by more than the gap; Alt; each line under its "Still open": true as written?
Then try to do what the thirteenth visit could not (its finding 2).

**5. The small ones** (about 10 minutes). Piece 2, sentence by sentence: true as written,
not true, or not tried.

**6. The thirteenth visit's findings** (about 5 minutes). From `last-visit.md`, findings 1
to 7: each in one line: repaired, not repaired (and is it listed in the entry in words
that are true?), or changed. (1 and 3 are the next release's: say only whether the lists
are true about them.)

**7. Five minutes of trying to confuse it**, with the four pieces together: a joined
chain that also closes; a chain closed onto a corner that carries a Fillet's edge; Undo
and Redo across each; Save, quit, reopen, and save again without an edit (`cmp` the two
files).

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, a sentence is false, something fails
or hangs, or work is lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything the entry lists as known, still open
or left (read those lists before you start); an Extrude from a base-plane sketch over a
part makes a new part (a Union joins them); Arc pressed in a Line chain is a three-point
arc; a Mirror or a Pattern whose seed is suppressed says nothing.

## What to hand back

The Write tool may refuse you files: keep your notes as you go with the shell
(`cat >> /private/tmp/claude-501/s/283008210176/scratchpad/tester14/notes.md <<'X' ... X`), so that nothing is lost if you are
stopped, and **your final message is the report**, at most 600 words:
- First line: one sentence: can a SolidWorks user build a part on this build without a
  guide, yes or no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- **Is there anything that should stop the tag today?** A loss of work, a wrong part or
  number given silently, a crash or a hang on an ordinary path, or a step back from what
  the thirteenth visit found to hold. Yes with the steps, or no.
- Per part of step 1: finished or not, the hand figure and the figure shown, what stopped
  you. Steps 2 to 5, case by case: "holds" or the finding.
- **Findings of kinds (b) and (c), worst first**, each with: the exact steps, the saved
  file that shows it, what happened, what should have. Mark any that loses work, silently
  gives a wrong part or a wrong number, or says something false.
- The thirteenth visit's findings, one line each.
- What you reached for and did not find, most costly first, in a few lines.
- Three marks, each with a sentence of why: of 25, "it does what it says"; of 25, "it
  tells the truth"; of 20, "a person who knows SolidWorks can use it without a guide".
  For comparison, the thirteenth visit (on v0.34.2) gave 22, 21 and 15.
- What you did not do. That no app of yours is left running (pgrep), and the path of
  `notes.md`.
