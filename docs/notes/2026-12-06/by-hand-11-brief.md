# By-hand session on Solid, the tag v0.34.1 (2026-12-06): the designer's eleventh visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Early this morning a designer like you
built three parts on it (a connecting link, a bearing cover, a slotted base plate), finished
all three, worked about 40 volumes by hand and found every one true to the last digit shown,
lost no work, and still said: "Not yet without a guide": 19 of 25 for "it does what it
says", 20 of 25 for "it tells the truth" and 13 of 20 for "a SolidWorks user needs no
guide". Their first trip: an Extrude from a sketch on a plane makes a part of its own that
must be joined by hand. Their worst: redrawing one line of a sketch, or "Delete ... only",
broke later features with words that called an edge "gone" that was on the screen. Since
that visit three repairs were merged and the version was tagged: a cut made Through All on
a small part (it wrote 23119.999 for 23120), a repeat that stands on the repeat of a Hole
that is switched off (it cut an image of another feature), and what the status says when a
feature fails while the part is rolled back. Each was read and run by a reviewer who did
not write it, and **nobody has used any of the three on the window as a designer would.**
You are that person. The architect grades the product on your report, and the pass mark is
90 of 100. Be hard on it and be exact: a finding with steps that an engineer can repeat is
worth ten impressions, and "I could not find how to" is a finding. A repair that works only
for the case that was reported is a finding too. Check your own arithmetic twice before you
call a number wrong. When something lands in a place you did not expect, find out where it
really is before you write it down (measure it, read its panel, look at a picture from two
sides).

## What you have

- The app, a fixed build of the tag that will not change while you work: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data SOLID_LOCK_DIR=<your work folder>/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1/solid-remote N <command>`. `help` lists the commands. The ones you
  need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`, `ui type ...`
  for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window points for the
  view (a click with the right button opens a menu), `key ...`, `grab out=frame.png` (a
  picture of the window; look at your pictures often with the Read tool), `crash` (ends
  the app at once, as a crash would, for the recovery check), `quit`. Read two demo
  scripts to learn how clicks, fields, lists, menus, drags and waits are done:
  /Users/edwardtan/git/solid-new/.worktrees/v016/demos/v0.33.sh and v0.34.sh , and the helpers under /Users/edwardtan/git/solid-new/.worktrees/v016/demos/lib/ .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/v016/README.md and the entries of
  /Users/edwardtan/git/solid-new/.worktrees/v016/CHANGELOG.md from the top down to and including v0.22 (they have a how-to per
  version; in the top entry, v0.34.1, read the three newest sections, "What failed is
  said whichever answer comes first", "A cut that goes through ends clear of the part"
  and "A repeat over a row that made nothing repeats nothing", and its known problems).
  Do not read source code or docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester11
  In it: `last-visit.md`, the whole report of this morning's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the link, the cover, the
  plate, the clamp, the bushing, the probes) and of three older ones: `enclosure.solid`
  (an enclosure whose Hole 1 is mirrored by Mirror 1, and Mirror 1 by Mirror 2),
  `bracket.solid` (a bracket with a Chamfer after a Cut) and `enclosure-utn.solid`.
  Pictures go in `pics/`, parts you save in `parts/`. Work on copies you make in
  `parts/`, never on the files in `old/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Import and export only from the command line: `solid part.step` opens a STEP file as
  a new document when started with `--remote`; `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid` export.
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
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 90 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling)

**1. The three repairs, as a designer meets them** (about 25 minutes). Work each figure by
hand first.
- **A cut that goes through.** `old/box-throughall-23119.999.solid` (a 40 x 20 x 30 box, a
  2 x 22 slot cut Through All): what does it read now? Then from new: the same slot from
  each of three other faces of the box; Through All both ways from a sketch on a plane
  through the middle; a round cut and a Hole, Through All; the same on a cylinder of radius
  15 and height 20, on a part 5 mm across, on one 2 mm across and on one 800 mm across; an
  Up to Next that leaves by the part's last face; an Up to Face on a slanted face. For
  each: the volume against your hand figure to every digit shown, whether the body says
  "about", and a picture from the far side (does the cut break through cleanly, with no
  skin left and nothing standing past the part?). A Blind cut typed to exactly the far
  face, and to 0.00002 past it (the changelog lists that one as known: is it as written?).
- **A repeat over a Hole that is switched off.** `old/enclosure.solid`: suppress Hole 1
  (the row's menu): what does every row below it say, what is the volume against your
  hand figure, what is cut (count the holes in a picture from above)? Switch it on again;
  suppress Mirror 1 alone; both; Undo through all of it. Then from new, on a plate of your
  own with two different Holes: a Linear Pattern of the second Hole and a Mirror of that
  pattern, a Circular Pattern of a Mirror, a Mirror on a plane you make (Plane): suppress
  the seed, then the middle row, then delete the seed (what does the question offer?).
  The count each row states against the holes you can count, every time. Save, quit,
  reopen with the seed suppressed: the same body?
- **What failed is said.** `old/bracket.solid`: select Cut 1, Roll Back; select Chamfer 1
  and type a size that cannot be (15): the whole status line, the tree's rows, the failed
  row's Properties. Is every sentence true at that moment? Roll Forward; Undo. The same not
  rolled back: is the failure said once? Then a part of your own with **two** features that
  fail at once (a fillet too large and a hole off the part), and a document with **two
  parts that each fail** (the changelog lists this as known: what do you see on the
  window?). After a repair, does the status stop naming the failure?

**2. This morning's findings, again** (about 10 minutes). `last-visit.md` lists ten
findings and a line of small ones. The changelog's known problems now list most of them.
For each of the ten, in one line: repaired, not repaired (and is it listed as known, in
words that are true?), or changed. Do not spend long: the steps are in the report.

**3. Two parts you have not built here before, the way you would build them in
SolidWorks** (about 30 minutes). Press the command first and then pick; press Extrude,
Revolve, Revolve Cut or Hole while still in the sketch. Work out each volume by hand first,
and check it twice.
- *A hinge leaf.* A plate 60 x 40 x 3. Along one 60 mm edge, three knuckles: each a tube
  of 8 outside diameter and 12 long, its axis along the edge and level with the plate's
  top face so that the knuckle is tangent to the plate's underside plane or as you would
  draw it, spaced 24 apart centre to centre (**one knuckle and a Linear Pattern**),
  **joined to the plate as one body**. A pin hole of 4 **right through all three knuckles
  in one cut, Through All, from the end face of the first**. Four countersunk holes for M4
  screws on the plate (**one Hole, a Linear Pattern, a Mirror**). A 5 mm fillet on the two
  free corners of the plate and a 0.5 mm chamfer on both ends of the pin hole.
- *A stepped shaft.* By Revolve: 20 dia for 30, 30 dia for 40, 24 dia for 25, on one axis.
  A circlip groove 1.3 wide and 1 deep on the 24 dia, 5 from its end (**Revolve Cut**). A
  keyway 6 wide, 3.5 deep and 20 long with round ends on the 30 dia (**a slot sketched on
  a plane above the shaft and cut Blind, or as you would do it**). A cross hole of 5
  through the 20 dia, 10 from its end (**a Hole on the round face, Through All**). A 1 mm
  chamfer on both ends and a 0.5 mm fillet in the two shoulders.

**4. Change each part hard, and change your mind** (about 15 minutes).
- Leaf: 60 to 90 long with four knuckles at 24; the plate 3 to 4 thick; the pin 4 to 5. Is
  the pin hole still through every knuckle, are the screws still mirrored, is the volume
  your hand figure?
- Shaft: the 30 dia to 36 and its length 40 to 50; the keyway 20 to 28 long; the groove to
  8 from the end. Does the keyway still sit on the surface at its depth, the cross hole
  still go through?
- Change your mind: suppress the knuckle (what do the pattern, the pin hole and the
  chamfers say?) and switch it on again; delete the keyway's sketch line and draw it
  again; "Delete ... only" wherever it is offered; Roll Back above the pin hole and make a
  feature below the bar fail.
- Save each, quit, reopen, save again without an edit and compare the two files byte for
  byte (`cmp`). Export each to STEP from the command line, open the STEP file as a new
  document and compare the volume to every digit the window shows.

**5. The claims** (about 5 minutes). For each bullet of the three newest sections of the
entry for v0.34.1: works, does not, or not tried, and for "does not" the steps. And for
each line of its known problems that you met: true as written, or not.

**6. Five minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything listed under "Known problems" in the
changelog's entry for v0.34.1 (read that list before you start); and: a part with two
bores that cross, or with a chamfer or a fillet that another cut interrupts, is written to
one decimal, and an approximate body with "about" to a few figures (by design: the window
writes only the digits it can vouch for; your hand figure should agree to what is
written); an Extrude from a base-plane sketch over a part makes a new part (there is no
Merge result: a Union joins them); Revolve Cut has no Reverse; a cut reaches only one part;
features cannot be dragged to a new place in the tree; there is no spot face, no drill
point; Plane takes a second face only with Shift; Mirror takes one feature; a typed Plane
name has no list.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is
lost if you are stopped; if the write is refused, keep notes as you go in `notes.md` and
put the whole report in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- The three repairs, case by case: what you did, the figure by hand and the figure shown,
  the sentence read, and "holds" or the finding.
- This morning's ten findings, item by item, one line each.
- Per part: finished or not, expected and shown volume with the closed form, what the hard
  changes did (did the design intent hold?), the STEP round trip, the tree as it ended.
- **Findings of kinds (b) and (c), worst first**, each with: what you did (exact steps an
  engineer can repeat, and the saved file that shows it), what happened, what should have,
  the picture that shows it, and which feature it concerns. Mark any that loses work or
  silently gives a wrong part or a wrong number.
- The table of claims from step 5.
- **The ranked list: what I reached for and did not find**, most costly first.
- What worked well enough that a SolidWorks user would not notice it.
- Your own marks, with one line of reason each: out of 25 for "it does what it says", out
  of 25 for "it tells the truth: sizes and volumes are right, nothing lands silently in a
  wrong place, no work is lost", and out of 20 for "a SolidWorks user needs no guide".
- What you did not get to.

Your final message is a digest of that report in at most 450 words: the first line, the
three marks, the three repairs in a line each, the new findings worst first in one line
each, the top five of the ranked list, the two clock times, and the path of `report.md`.
