# By-hand session on Solid, the build of 2026-12-02 13:16 (v0.30.6, in its release check): the designer's fourth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. This morning a designer like you built
three parts on it and said: "No, not without a guide", 15 of 25 for "it does what it says"
and 10 of 20 for "a SolidWorks user needs no guide". Eight engineers then repaired what that
visit found. Each repair was checked by its own engineer and by scripts; nobody who did not
write the code has used the result as a whole. You are that person. The architect will grade
the product on your report, and the pass mark is 90 of 100. Be hard on it and be exact: a
finding with steps that an engineer can repeat is worth ten impressions, and "I could not
find how to" is a finding. Do not be kind because things were repaired: a repair that works
only for the case that was reported is a finding too.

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
  down to and including v0.22 (they have a how-to per version). Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester4
  In it: `last-visit.md`, the findings of this morning's visit with their steps, and `old/`,
  copies of the three parts that visit saved (flange, bracket, enclosure). Pictures go in
  `pics/`.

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

## What to do, in this order (about 100 minutes in all)

**1. This morning's findings, again** (about 15 minutes). For each of the twelve numbered
findings in `last-visit.md`, repeat its steps (on the copy in `old/` where it names a saved
part, otherwise from new) and say: repaired, not repaired, or repaired but. Then take each
one step to the side, the way a designer would meet it next: another radius, the other
plane, the other pick order, a second feature after it, the same on a different part.

**2. Three parts you have not built here before, the way you would build them in
SolidWorks** (about 45 minutes). Work out each volume by hand first.
- *Pillow block.* One profile on the Front plane, extruded 50 symmetric about that plane: a
  base 120 x 12; a round boss 60 dia whose centre is 45 above the bottom of the base, on the
  middle; the sides of the pedestal run straight down from the boss's widest points to the
  base, so the pedestal is 60 wide; a bore of 35 through the boss. Then: two gussets 8 thick
  on the Front plane, one each side, from the top of the base to the side of the pedestal,
  20 along the base and 20 up the pedestal, the second as a mirror of the first; two
  mounting slots through the base, 11 wide and 10 between centres, lengthwise, their middles
  45 from the middle of the block; a 6 mm oil hole from the top of the boss down into the
  bore; 3 mm fillets where the pedestal meets the base; a 1 mm chamfer on both ends of the
  bore.
- *Vented cover.* A plate 150 x 90 x 4 centred on the origin, corners rounded 8; a rim 2
  wide and 3 high standing on its top all round the edge; a grid of 5 x 4 vent holes of 5
  dia at 12 pitch, through, the middle of the grid 35 left of the plate's middle; a window
  40 x 24 with its corners rounded 3, through, its middle 40 right of the plate's middle;
  four M4 countersunk holes from the top, each 8 in from both edges at a corner.
- *Knob.* A revolved body: a neck 25 dia x 6 tall, and on it a head 40 dia x 18 tall, the
  head's top edge filleted 4. A D bore from the underside, 14 deep: 6 dia with a flat 2.5
  from the centre. Twelve grip flutes down the side of the head: a 6 dia circle centred on
  the head's rim, cut the full height of the head, repeated round the axis. A radial M4
  tapped hole through the neck into the bore, on the side away from the flat.

**3. Change each part hard** (about 15 minutes), because design intent is what a SolidWorks
user judges by:
- Pillow block: base length 120 to 160; boss centre height 45 to 60; bore 35 to 40; depth
  50 to 70. Are the gussets still against the pedestal and mirrored, the slots still 45
  from the middle and through, the oil hole still into the bore?
- Cover: length 150 to 180; thickness 4 to 6; grid 5 x 4 to 6 x 4. Does the rim follow, are
  the corner holes still 8 from both edges, the vents still through, the grid and the window
  where they were from the middle?
- Knob: head 40 to 50 dia; flutes 12 to 16; bore 6 to 8. Are the flutes still on the rim
  and full height, the tapped hole still into the bore?
- In any part: Roll Back to before a hole, add a feature, Roll Forward; make a feature fail
  on purpose and see what the rest does; undo and redo through it; save, quit, reopen; edit,
  do not save, `crash`, start again and take the work back; close with unsaved changes and
  answer the question each of the three ways.
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume.

**4. The claims** (about 10 minutes). For each bullet of the top changelog entry (v0.30.6),
one word: works, does not, or not tried, and for "does not" the steps.

**5. Fifteen minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: features cannot be dragged to a new place in the
tree; under an approximate feature a part takes references only while that feature is the
last one; a hidden edge that is picked is not highlighted through the faces in shaded
views; a Hole's "through" depth is typed.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is lost
if you are stopped), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The twelve findings of this morning: repaired, not repaired, or repaired but, each with
  what you saw one step to the side.
- Per new part: finished or not, expected and shown volume, what the hard changes did (did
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
three marks, how many of the twelve are repaired, the findings worst first in one line
each, the top five of the ranked list, and the path of `report.md`.
