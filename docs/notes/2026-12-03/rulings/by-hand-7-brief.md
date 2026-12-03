# By-hand session on Solid, the build of 2026-12-03 03:07 (v0.33.5, on `main`): the designer's seventh visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Three hours ago a designer like you
built three parts on it, finished all three with every volume right, and still said: "No, a
SolidWorks user still needs a guide", 21 of 25 for "it does what it says", 21 of 25 for "it
tells the truth" and 15 of 20 for "a SolidWorks user needs no guide". Since then engineers
repaired what that visit found: a face is meant to keep its name through a cut and a
mirror, so that Sketch on Face lands on the face; the sketch is meant to say truly what
still holds it; a dimension across a centreline is a diameter; Sketch Mirror takes points;
a Hole with Up to Next builds from every side; the status names what a click will pick.
Each piece was checked by its own engineer and by scripts; nobody who did not write the
code has used the result as a whole. You are that person. The architect will grade the
product on your report, and the pass mark is 90 of 100. Be hard on it and be exact: a
finding with steps that an engineer can repeat is worth ten impressions, and "I could not
find how to" is a finding. Do not be kind because things were repaired: a repair that
works only for the case that was reported is a finding too. Check your own arithmetic
twice before you call a number wrong. And when something lands in a place you did not
expect, find out where it really is before you write it down (measure it, read its
panel, look at a picture from two sides): last time a sketch was reported as lying on the
base plane through the origin when it lay on the face and only its label was wrong.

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
  /Users/edwardtan/git/solid-new/.worktrees/tester/demos/v0.33.sh and v0.32.sh .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/tester/README.md
  and the entries of /Users/edwardtan/git/solid-new/.worktrees/tester/CHANGELOG.md from the top
  down to and including v0.22 (they have a how-to per version; the top four, v0.33.5 to
  v0.33.2, are new since the last visit). Do not read source code or docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester7
  In it: `last-visit.md`, the whole report of last night's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the hub, the finned
  block, the clevis and their variants). Pictures go in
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

**1. Last night's findings, again** (about 20 minutes). `last-visit.md` has eight findings
(the last two are lists of small things: take each item of them), three items marked
"repaired, but" (N2, N4, F7) and a list of ten things reached for and not found. For each,
repeat its steps (on the copy in `old/` where it names a saved part, otherwise from new)
and say: repaired, not repaired, or repaired but. Then take each one step to the side, the
way a designer would meet it next: another size, the other plane, the other pick order, a
second feature after it, the same on a different part. In particular:
- Sketch on Face on the fins' base top after the slot, on the clevis's ear after the
  Mirror, on each piece of a face that a cut has divided in two, on a face of a pattern's
  copy, on the inside of a Shell. Where does the sketch really lie, what does its panel
  say, and does a hole made from it follow when the part is resized? Where the window
  says a sketch is "fixed", is that true, is it said clearly, and can you make it follow?
- The clevis's chamfer on the pin hole's rim through the resize that lost it.
- The hub's tapped hole with Up to Next from all four sides, and over the keyway.
- The clevis's ear: what the sketch says holds it, a Tangent given twice, a Length that
  adds nothing; and anything else you can think of that should be refused as redundant,
  or that is refused and should not be.
For each thing reached for: there now, or not, and if there, whether a SolidWorks user
would find it without being told.

**2. Three parts you have not built here before, the way you would build them in
SolidWorks** (about 45 minutes). Press the command first and then pick, as you would there;
press Extrude or Revolve while still in the sketch, as you would there. Work out each
volume by hand first, and check it twice.
- *A stepped shaft.* Revolved from half a profile beside a centreline, **dimensioned by
  its diameters**: a journal 20 dia x 30 long, then a middle 32 dia x 50 long, then an end
  24 dia x 25 long, all on one axis (105 long in all). A 1 mm chamfer on both outer ends.
  A retaining-ring groove in the journal, 1.5 wide and 18 dia at its bottom, starting 5
  from the journal's free end. A cross hole of 6 right through the middle section, square
  to the axis, at the middle of its length. Two flats on the 24 end, 19 across the flats,
  15 long from the free end, parallel to the cross hole's axis.
- *An angle bracket.* A base 80 wide x 50 deep x 8 thick. A wall 80 wide x 8 thick,
  standing 40 above the base's top along its back edge, flush with the back. Two
  triangular gussets, each 6 thick, running 25 along the base from the wall's front and
  25 up the wall, one 10 in from each end of the 80 width (make one and mirror it). Four
  holes of 6.6 through the base: 12 either side of the middle of the width, at 10 and at
  28 from the front edge (**one point, mirrored in the sketch**, one Hole). An obround
  slot through the wall, 20 long over all and 9 wide, lying along the width, centred on
  it, its centre 22 above the base's top (**sketched on the wall's front face**, after
  the gussets are there). A 3 mm fillet in the inside corner between wall and base,
  between the two gussets.
- *A tray.* A block 90 x 60 x 20, shelled to a wall and floor of 2, open at the top. Four
  standoffs on the floor, 8 dia and 10 high, their centres 8 from the two nearest inner
  walls, each with a hole of 3, 8 deep from its top. Vent slots through the floor: each
  2 wide and 12 long (square ends), lying along the 60 direction, a grid of 6 by 2: six
  at a pitch of 5 along the 90 direction, two rows at a pitch of 20, the grid centred on
  the floor (**one slot and one Linear Pattern with a second direction**). A notch in the
  middle of one long wall, 20 wide and 8 deep from the rim. Then, as an afterthought, a
  locating rib on the floor **sketched on the floor's inside face after the vents are
  cut**: 2 thick, 4 high, 30 long, along the 90 direction, on the middle of the floor
  between the two rows of vents.

**3. Change each part hard** (about 15 minutes), because design intent is what a SolidWorks
user judges by:
- Shaft: the middle 32 to 40 and 50 to 70 long; the journal 20 to 22. Do the other
  diameters stay, is the cross hole still at the middle of the middle section and right
  through, is the groove still 5 from the end and (your choice of intent, say which) 18 at
  its bottom or 1 deep, are the flats still 19 across and 15 long?
- Bracket: width 80 to 100; wall 40 to 55 high; gussets 25 to 30; base 8 to 10 thick. Are
  the gussets still 10 in from each end, the four holes still 12 either side of the
  middle, the slot still centred and 22 above the base's top, the fillet still there?
- Tray: 90 to 110 long and 20 to 25 high; wall 2 to 2.5; six vents in a row to eight, and
  the two rows 20 apart to 24 apart. Are the standoffs still 8 from the inner walls, the
  grid still centred, the vents still through the floor, the rib still on the floor
  between the rows, the notch still in the middle of its wall?
- In any part: Roll Back to before a hole, add a feature, Roll Forward; make a feature fail
  on purpose and see what the rest does and what the window shows you to repair it; undo
  and redo through it; save, quit, reopen; edit, do not save, `crash`, start again and take
  the work back; close with unsaved changes and answer the question each of the three ways.
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume, to every digit the window shows, and the name the part arrives under.

**4. The claims** (about 10 minutes). For each bullet of the top four changelog entries
(v0.33.5, v0.33.4, v0.33.3, v0.33.2), one word: works, does not, or not tried, and for
"does not" the steps. And five things the last visit did not get to: Sketch Fillet,
Convert and Offset pressed first; From two edges; Measure; Section; a Dimension between
two edges of the part.

**5. Ten minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them (all in repair or being built now): with a feature
command pressed first and one pick made, pressing another feature command builds that
command on the pick (one Undo takes it back); a Hole with features after it repeats with
its default direction but not along a picked edge, axis or face; a round rim is taken as
a Linear Pattern's direction and refused only at Return; a Hole straight on a round face
still needs a plane, a sketch and a point; Delete on a feature that others are built on
is refused (Shift+Delete removes the whole part); an edge cannot be added to a Fillet
that is already made; a profile typed as a chain keeps segment lengths (dimension the
diameters yourself); features cannot be dragged to a new place in the tree; there is no
spot face; half a pointed cone by Revolve is approximate; two holes that touch each other
make the part approximate.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is lost
if you are stopped; if the write is refused, keep notes as you go and put the whole report
in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- Last night's findings, item by item, and the three "repaired, but": repaired, not
  repaired, or repaired but, each with what you saw one step to the side; and the ten
  things reached for: there or not.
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
three marks, how many of last night's items are repaired, the new findings worst first in one
line each, the top five of the ranked list, the two clock times, and the path of
`report.md`.
