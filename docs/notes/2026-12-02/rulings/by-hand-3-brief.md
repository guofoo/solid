# By-hand session on Solid, the build of 2026-12-02 09:40 (v0.30.4, not yet tagged): the designer's third visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Yesterday a designer like you could not
use it without a guide. Since then sixteen versions were built from what two by-hand
sessions asked for, four independent code reviews found 52 faults in them, and most of the
repairs are in the build you have. Every piece was checked by its own engineer and by
scripts. Nobody who did not write the code has used the result as a whole. You are that
person. The architect will grade the product on your report: 25 of 100 points are "it does
what it says", 20 are "a SolidWorks user needs no guide", and the pass mark is 90. Be hard
on it and be exact: a finding with steps that an engineer can repeat is worth ten
impressions, and "I could not find how to" is a finding.

## What you have

- The app, a fixed build that will not change while you work (everything through v0.30 and the fix releases v0.30.1 to v0.30.4; it is not tagged yet because one automated test of the file lock failed in the release check, which is being looked into):
  /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid
  Do NOT run cargo or rebuild anything: other agents are building on this machine, which is
  therefore slow. Wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  `SOLID_DATA_DIR` keeps the app's recovery copies and recent list in your own folder.
- Drive it with /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote N <command>.
  `help` lists the commands. The ones you need: `ui find role=static_text` (every text in
  the window: tree, panel, status bar), `ui find role=button`,
  `ui act q='role=button name="Extrude"' press wait=1`, `ui type ...` for fields,
  `mouse k=move|click x=.. y=..` and `click x= y=` in window points for the view (a click
  with the right button opens a menu), `key ...`, `grab out=frame.png` (a picture of the
  window; look at your pictures often with the Read tool), `crash` (ends the app at once,
  as a crash would, for the recovery check), `quit`. Read two demo scripts to learn how
  clicks, fields, menus and waits are done:
  /Users/edwardtan/git/solid-new/.worktrees/tester/demos/v0.28.sh and v0.22.sh .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/tester/README.md
  and the entries of /Users/edwardtan/git/solid-new/.worktrees/tester/CHANGELOG.md from the top
  down to and including v0.22 (they have a how-to per version). Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester3

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Import and export only from the command line: `solid part.step` opens a STEP file as
  a new document when started with `--remote`; `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid` export.
- Stop every app you start with `solid-remote N quit` (or `crash`, for the recovery check
  only) and confirm with pgrep that it has gone. Never use kill or pkill. Leave no process
  behind.
- No network requests. Change nothing under /Users/edwardtan/git/ .
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 90 minutes in all)

**1. The three parts, built the way you would build them in SolidWorks** (about 40
minutes). Work out each volume by hand first. Use what is there now: circles by diameter, a
rectangle from its centre, Dimension as a tool, dimensions to the origin and to the part's
edges, Convert, patterns and mirrors inside a sketch, reference planes, Through All and Up
to, holes by screw size, a Rib, features mirrored and patterned, the tree and its menus.
- *Pipe flange*: disc 120 dia x 12; hub 60 dia standing 30 above it; bore 40 through; six
  M8 counterbored bolt holes on a 95 pitch circle; 2 mm chamfer on the bore's top edge; 3 mm
  fillet where hub meets disc; an O-ring groove under the disc, 3 wide, 2 deep, mean
  diameter 75.
- *Angle bracket*: base 80 x 60 x 6, wall 60 high and 6 thick along one 80 mm edge, one
  L-shaped body; 5 mm fillet inside the corner; two gussets 6 thick, 30 x 30, 10 mm in from
  each end, as ribs if you can; two slots in the base 9 wide, 20 between centres, 20 from
  each end, cut Through All; two holes of 7 in the wall, 15 from the top edge and 20 from
  each end, placed so that they stay there.
- *Enclosure*: box 100 x 70 x 40, centred on the origin, its four vertical corners rounded
  6 mm, shelled to a 2 mm wall, top open; four bosses 8 dia x 30 high on the inner floor, 10
  mm in from each inner corner, each with an M3 tapped hole 12 deep; five vents 2 x 15
  through one long wall, 8 mm apart, cut so that they stay through; a notch 10 wide and 6
  deep in the top edge of a short wall; 1 mm chamfer round the outer bottom edge. Export it
  to STEP and STL from the command line, then open the STEP file again as a new document
  (`solid --remote enclosure.step`), compare the volume, and drill one more hole in the
  imported part.

**2. Change each part hard** (about 20 minutes), because design intent is what a SolidWorks
user judges by:
- Flange: disc thickness 12 to 20; hub diameter 60 to 70; bolt size M8 to M10.
- Bracket: length 80 to 120; wall height 60 to 80. Are the gussets still 10 mm from their
  ends, the holes still 15 from the top and 20 from the ends, the slots still 20 from the
  ends and through?
- Enclosure: length 100 to 140, wall 2 to 3. Is it still centred, are the bosses still 10
  from the inner corners and 30 high, the vents still through?
- In any part: delete one side of an outline and draw two lines in its place; Trim
  something; make a feature fail on purpose and see what the rest does; Roll Back to before
  a hole, add a feature, Roll Forward; flip a cut with Reverse Direction and back; Delete a
  feature by clicking its face; undo and redo through all of it; save, quit, reopen.
- Edit a part, do not save, `crash`, start again: is the work offered back, and right?

**3. The claims** (about 15 minutes). For each bullet of the changelog entries from the top
down to v0.22, one word: works, does not, or not tried, and for "does not" the steps.

**4. Fifteen minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known and in repair right now, one line at most if you hit them: STEP import drops an open
sheet without saying so, refuses some valid cones and counterbores that break an edge, and
cannot open a native document named `.step`; opening one file in two copies of Solid can
warn wrongly.

## What to hand back (as your final message; you cannot write a report file, so the message is the report)

- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- Per part: finished or not, expected and shown volume, what the hard changes did (did the
  design intent hold?), the tree as it ended.
- **Findings of kinds (b) and (c), worst first**, each with: what you did (exact steps an
  engineer can repeat), what happened, what should have, the picture that shows it, and
  which feature it concerns. Mark any that loses work or silently gives a wrong part.
- The table of claims from step 3.
- **The ranked list: what I reached for and did not find**, most costly first, with how
  many times and whether it stopped, slowed or only surprised you.
- What worked well enough that a SolidWorks user would not notice it.
- Your own marks, with one line of reason each: out of 25 for "it does what it says", and
  out of 20 for "a SolidWorks user needs no guide".
- What you did not get to.
