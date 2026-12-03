# By-hand session on Solid, the build of 2026-12-02 18:41 (v0.32, in its release check): the designer's fifth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Early this afternoon a designer like you
built three parts on it and said: "No: a SolidWorks user still needs a guide", 17 of 25 for
"it does what it says", 19 of 25 for "it tells the truth" and 11 of 20 for "a SolidWorks
user needs no guide". Since then engineers repaired what that visit found and built two new
versions on top (holes at the points of a sketch, holes on round faces), and a reviewer who
ran probes against that work found eleven more faults, which were repaired too. Each piece
was checked by its own engineer and by scripts; nobody who did not write the code has used
the result as a whole. You are that person. The architect will grade the product on your
report, and the pass mark is 90 of 100. Be hard on it and be exact: a finding with steps
that an engineer can repeat is worth ten impressions, and "I could not find how to" is a
finding. Do not be kind because things were repaired: a repair that works only for the case
that was reported is a finding too.

## What you have

- The app, a fixed build that will not change while you work:
  /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data SOLID_LOCK_DIR=<your work folder>/locks /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
- Drive it with /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote N <command>.
  `help` lists the commands. The ones you need: `ui find role=static_text` (every text in
  the window: tree, panel, status bar), `ui find role=button`,
  `ui act q='role=button name="Extrude"' press wait=1`, `ui type ...` for fields,
  `mouse k=move|click x=.. y=..` and `click x= y=` in window points for the view (a click
  with the right button opens a menu), `key ...`, `grab out=frame.png` (a picture of the
  window; look at your pictures often with the Read tool), `crash` (ends the app at once,
  as a crash would, for the recovery check), `quit`. Read two demo scripts to learn how
  clicks, fields, lists, menus and waits are done:
  /Users/edwardtan/git/solid-new/.worktrees/tester/demos/v0.28.sh and v0.22.sh .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/tester/README.md
  and the entries of /Users/edwardtan/git/solid-new/.worktrees/tester/CHANGELOG.md from the top
  down to and including v0.22 (they have a how-to per version; the top five are new since the last visit). Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester5
  In it: `last-visit.md`, the whole report of this afternoon's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the pillow block, the
  covers, the knobs, and the morning's flange, bracket and enclosure). Pictures go in
  `pics/`, parts you save in `parts/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Import and export only from the command line: `solid part.step` opens a STEP file as
  a new document when started with `--remote`; `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid` export.
- Stop every app you start with `solid-remote N quit` (or `crash`, for the recovery check
  only) and confirm with pgrep that it has gone. Never use kill or pkill. Leave no process
  behind. If the window asks Save, Do Not Save or Cancel on the way out, answer it.
- No network requests. Change nothing under /Users/edwardtan/git/ .
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 100 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling)

**1. This afternoon's findings, again** (about 20 minutes). `last-visit.md` has fourteen
findings, F1 to F14, the two of the morning that were only partly repaired (the rows 6 and
12 of its first table), and a list of ten things reached for and not found. For each
finding repeat its steps (on the copy in `old/` where it names a saved part, otherwise from
new) and say: repaired, not repaired, or repaired but. Then take each one step to the side,
the way a designer would meet it next: another size, the other plane, the other pick order,
a second feature after it, the same on a different part. For each of the ten things
reached for: there now, or not, and if there, whether a SolidWorks user would find it
without being told.

**2. Three parts, the way you would build them in SolidWorks** (about 45 minutes). Work
out each volume by hand first.
- *The knob, again.* It could not be finished last time. A revolved body this time: a neck
  25 dia x 6 tall, and on it a head 40 dia x 18 tall, the head's top edge filleted 4. A D
  bore from the underside, 14 deep: 6 dia with a flat 2.5 from the centre. Twelve grip
  flutes down the side of the head: a 6 dia circle centred on the head's rim, cut the full
  height of the head, repeated round the axis. A radial M4 tapped hole through the neck
  into the bore, on the side away from the flat.
- *A bearing cap.* Revolved: a flange 80 dia x 8, and on it a boss 40 dia standing 20
  above the flange, with a bore 25 dia, 15 deep, from the underside. Four clearance holes
  for M6 on a 62 pitch circle, counterbored from the top, placed the way the Hole Wizard
  would place them (points in a sketch). A 2 mm fillet where the boss meets the flange; a
  1 mm chamfer round the top of the boss. A 4 mm grease hole drilled radially through the
  boss's wall into the bore, 10 above the flange's top. An O-ring groove under the flange,
  3 wide, 2 deep, mean diameter 50.
- *A U channel.* A U profile 60 wide, 40 high, wall 3, extruded 200, inside corners rounded
  3. In the web (the 60 wide face) a grid of slots, 2 across and 8 along: each slot 6 wide
  and 14 between centres along the channel, 20 mm pitch along and 24 across, the grid
  centred on the web. In each flange (the 40 high faces) two holes of 9, 15 from the top
  edge and 25 from each end, drilled through both flanges at once. A notch 20 wide and 10
  deep in the web at one end, on the middle.

**3. Change each part hard** (about 15 minutes), because design intent is what a SolidWorks
user judges by:
- Knob: head 40 to 50 dia; flutes 12 to 16; bore 6 to 8. Are the flutes still on the rim
  and full height, the tapped hole still into the bore?
- Bearing cap: flange 80 to 100 and the pitch circle 62 to 80; boss height 20 to 30; bore
  25 to 30. Are the four holes still on their circle and counterbored, the grease hole
  still 10 above the flange and into the bore, the groove where it was?
- U channel: length 200 to 300 and the grid from 8 to 12 along; flange 40 to 60; wall 3 to
  4. Is the grid still centred, are the flange holes still 15 from the top and 25 from the
  ends and through both flanges, the notch on the middle?
- In any part: Roll Back to before a hole, add a feature, Roll Forward; make a feature fail
  on purpose and see what the rest does and what the window shows you to repair it; undo
  and redo through it; save, quit, reopen; edit, do not save, `crash`, start again and take
  the work back; close with unsaved changes and answer the question each of the three ways;
  press Save and then Quit at once, twice.
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume and the name the part arrives under.

**4. The claims** (about 10 minutes). For each bullet of the top five changelog entries
(v0.32, v0.31.3, v0.31.2, v0.31.1, v0.31), one word: works, does not, or not tried, and for
"does not" the steps.

**5. Ten minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: features cannot be dragged to a new place in the
tree; Hole does not make its own plane over a round face; there is no spot face; half a
pointed cone by Revolve is approximate; two holes that touch each other make the part
approximate; a sketch command wants its selection before it is pressed (in repair now);
a Linear Pattern has one direction (in repair now).

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is lost
if you are stopped), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- This afternoon's fourteen findings and the morning's two: repaired, not repaired, or
  repaired but, each with what you saw one step to the side; and the ten things reached
  for: there or not.
- Per part: finished or not, expected and shown volume, what the hard changes did (did
  the design intent hold?), the STEP round trip, the tree as it ended.
- **Findings of kinds (b) and (c), worst first**, each with: what you did (exact steps an
  engineer can repeat, and the saved file that shows it), what happened, what should have,
  the picture that shows it, and which feature it concerns. Mark any that loses work or
  silently gives a wrong part or a wrong number.
- The table of claims from step 4.
- **The ranked list: what I reached for and did not find**, most costly first, with how
  many times and whether it stopped, slowed or only surprised you.
- What worked well enough that a SolidWorks user would not notice it.
- Your own marks, with one line of reason each: out of 25 for "it does what it says", out
  of 25 for "it tells the truth: sizes and volumes are right, nothing lands silently in a
  wrong place, no work is lost", and out of 20 for "a SolidWorks user needs no guide".
- What you did not get to.

Your final message is a digest of that report in at most 450 words: the first line, the
three marks, how many of the sixteen are repaired, the new findings worst first in one
line each, the top five of the ranked list, the two clock times, and the path of
`report.md`.
