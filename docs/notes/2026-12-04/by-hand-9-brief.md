# By-hand session on Solid, the build of 2026-12-04 (v0.34.1): the designer's ninth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Last evening a designer like you
built three parts on it, finished all three, and still said: "No, a SolidWorks user still
needs a guide", 21 of 25 for "it does what it says", 18 of 25 for "it tells the truth"
and 15 of 20 for "a SolidWorks user needs no guide": lower than the visit before. The
marks fell on the newest commands: a Revolve Cut that cut about the wrong axis, a
"Delete ... only" that left a part with no body, a chamfer's volume and a bore's last
digit that were not true, edges called lost that were built, a pattern of holes that
failed whole. A reviewer then found three ways to lose work by leaving a command and
pressing Delete. Since then nothing new has been built: a night and a day of repairs
only, seventeen of them, each read and run by a reviewer who did not write it before it
was merged, and the whole read once more before the tag. Nobody has used the result as a
designer would. You are that person. The architect will
grade the product on your report, and the pass mark is 90 of 100. Be hard on it and be
exact: a finding with steps that an engineer can repeat is worth ten impressions, and "I
could not find how to" is a finding. Do not be kind because things were repaired: a
repair that works only for the case that was reported is a finding too. Check your own
arithmetic twice before you call a number wrong. When something lands in a place you did
not expect, find out where it really is before you write it down (measure it, read its
panel, look at a picture from two sides).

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
  /Users/edwardtan/git/solid-new/.worktrees/tester/demos/v0.33.sh and v0.32.sh , and for
  the newest commands demos/lib/v034-cylinder-hole.py , v034-edges-delete.py and v034-revolve-cut.py .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/tester/README.md
  and the entries of /Users/edwardtan/git/solid-new/.worktrees/tester/CHANGELOG.md from the top
  down to and including v0.22 (they have a how-to per version; the top entry, v0.34.1,
  is new since the last visit, and v0.34's entry now says what was found in it). Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester9
  In it: `last-visit.md`, the whole report of last evening's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the sheave, the plate,
  the clamp, the bracket, the probes). Pictures go in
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

## What to do, in this order (about 100 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling. Last evening's visit took 45 of its 100 minutes and left a list of things not tried: use the time)

**1. Last evening's findings, again** (about 25 minutes). `last-visit.md` has eight
findings (the eighth is a list: take each item), a table of claims with five "does not",
and a ranked list of eleven things reached for and not found. For each, repeat its
steps (on the copy in `old/` where it names a saved part, otherwise from new) and say:
repaired, not repaired, or repaired but. Then take each one step to the side, the way a
designer would meet it next. In particular:
- **Revolve Cut** on a sketch on a base plane over the part: pressed in the open sketch,
  with the sketch selected, pressed first; with no centreline, one, two; with lines
  projected from the part in the sketch. Does it take the part without Shift, and does it
  ever turn the profile about a line you did not draw as a centreline? A profile over one
  part but dimensioned from a neighbouring part's edge: which part is cut?
- **A cut that leaves two pieces**: the sheave's rim from 80 to 100 with the groove left
  where it was. Is it said, where, and does it stay said? And after you undo it?
- **"Delete ... only"** on the plate's boss (`old/plate-built.solid`): what is left, what
  the view shows, what the rows say, and the repair the window names, followed to the
  end. Then "Delete 6". Then Delete on a Loft and on a Sweep you make: what the status
  says went.
- **Leaving a command, then Delete**, each from a clean selection: press Plane,
  Shift-click the first of two faces, press Escape (and again with Cancel Plane), press
  Delete. Press Revolve, click an unused sketch, leave the list of axes by Escape, by
  another command, by Undo, then Delete. Press Use Pick on a sketch, click a face, press
  Plane. With Edges open on one Fillet, press ANOTHER row in the tree (another Fillet,
  the box, another part's heading), read the status, then press Delete (and Shift+Delete
  for a heading). With Use Pick waiting for a face, click empty space in the view, then
  Delete. Is anything deleted, or made, that you did not ask for? Is what the status
  says is selected, what the tree lights and what Delete removes ever not the same
  thing? Save and look at the rows.
- **The clamp** (`old/clamp-built.solid`): the volume at each step against your hand
  figures of last evening; the chamfer on the two rims that the slit cuts (the window now
  writes fewer digits there: is what it writes true?); export it to STEP from the command
  line and open the STEP file; bore 20 to 24, then Edges on the Chamfer: how many edges,
  how many lost? Take one rim out, Finish, put it back.
- **The bracket** (`old/bracket.solid`): its volume in the window and opened from its own
  STEP file.
- **A Circular Pattern of 4 of a set screw** on the sheave (`old/sheave-built.solid`),
  where one copy lands in the other set screw: what the row, the panel and the status
  say, and the volume. Then a Linear Pattern of holes on a plate with one copy off the
  edge, one over a pocket, one over a step.
- **In Edges** on a Fillet of a part you have just resized: click at once, before the
  part has finished rebuilding. What does it say, is anything lit, and after Finish how
  many edges has the Fillet?
- **A point clicked where two lines cross**, next to a grid point, and on a line next to
  the part's edge in a sketch on a face: is what the status names before the click where
  the point is afterwards, and what it is tied to?
- **A typed size and a control**: type a depth, change End, press Return; type a size,
  tick Suppressed or Both sides, press Return; save and reopen: what does the file hold?
For each thing reached for last evening: there now, or not. (A cylinder's outline as a
reference in a sketch, Collinear, a Plane's second face after a plain click, a drill
point: these are built or asked for and are held back on purpose; one line each if you
miss them again.)

**2. Three parts you have not built here before, the way you would build them in
SolidWorks** (about 45 minutes). Press the command first and then pick; press Extrude,
Revolve, Revolve Cut or Hole while still in the sketch. Work out each volume by hand
first, and check it twice.
- *A flanged bushing*, **sketched on the Right plane**. Revolved from half a profile
  beside a centreline: a flange 70 dia and 8 thick; a sleeve 36 dia standing 30 proud of
  the flange; a bore of 24 right through. A 2 mm fillet at the foot of the sleeve. An
  O-ring groove inside the bore by **Revolve Cut**: 3 wide, 1.5 deep, its near side 10
  from the sleeve's free end, **dimensioned from the bore's edge and the free end**. Six
  bolt holes of 6.6 through the flange on a pitch circle of 54 (one hole and a Circular
  Pattern). A notch 10 wide cut 6 into the flange's rim at one bolt hole's place, **so
  that one copy of the pattern lands in the notch**. A grease hole of 3 drilled straight
  on the round outside of the sleeve, 15 from the free end, Up to Next into the bore. A
  1 mm chamfer on both rims of the bore.
- *A manifold block.* A block 60 x 40 x 30. A main bore of 12 right through the 60
  direction, in the middle of the 40 x 30 face. A cross bore of 12 right through the 40
  direction, **meeting the main bore** at its middle. On the top (60 x 40) face: a pocket
  20 x 12 and 3 deep, somewhere off the middle; then a hole of 5, Blind 10, and a Linear
  Pattern of it, 4 at 14 along the 60 direction, **placed so that one copy is over the
  pocket**. Two counterbored mounting holes (6.6 through, 11 dia counterbore 6.5 deep)
  at one end, and a **Mirror** of them to the other end. A 2 mm chamfer on the four
  upright edges.
- *A lever arm.* Two bosses, 30 dia and 20 dia, 80 apart between centres, joined by a
  web whose sides are **tangent-looking straight lines from one circle to the other,
  drawn by clicking on the circles** (tie them as you would), all extruded 10 **Mid
  Plane**. The large boss raised to 16 thick and the small to 12, each about the middle.
  A bore of 16 through the large boss and 10 through the small. A slot 6 wide through
  the web, 30 long over all, on the centre line, in the middle between the bosses. A 3 mm
  fillet where the large boss meets the web, on one side; then, as an afterthought,
  **the same Fillet given the other side's edge and the small boss's edges**.

**3. Change each part hard, and change your mind** (about 20 minutes), because design
intent is what a SolidWorks user judges by:
- Bushing: sleeve 30 to 40 proud; bore 24 to 28; flange 70 to 80 with the pitch circle
  to 62. Is the groove still 10 from the free end and 1.5 deep from the bore, the grease
  hole still 15 from the free end and into the bore, the bolt holes on their circle, the
  count the pattern states still the count of holes you can see?
- Block: 60 to 70 long; the pocket moved 10 along; the pattern's spacing 14 to 12. Which
  copies are over the pocket now, what do they drill, what does the row say? Main bore
  12 to 14: the volume to the digits the window writes, against your hand figure.
- Lever: centres 80 to 100; large boss 30 to 36; web 10 to 8. Are the web's sides still
  on the circles, the slot still in the middle, the fillets there?
- **Change your mind.** On the bushing: delete the Fillet at the sleeve's foot; delete
  the Revolve Cut; delete the first feature and read what would go, then cancel. On the
  block: "Delete ... only" on the pocket if it is offered; delete the seed hole of the
  pattern; delete the Mirror. On the lever: take one edge out of the Fillet with Edges
  and put it back; delete the slot.
- In any part: Roll Back to before a hole, press Hole first, add it, Roll Forward; make a
  feature fail on purpose and repair it with what the window tells you; undo and redo
  through it; save, quit, reopen; edit, do not save, `crash`, start again and take the
  work back; open a second file from the recent list **while a command is waiting for a
  pick**, then press Delete in the new document: is anything of it gone?
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume, to every digit the window shows, and the name the part arrives
  under. Open each saved part, save it again without an edit, and compare the two files
  byte for byte (`cmp`).

**4. The claims** (about 10 minutes). For each bullet of the entry for v0.34.1 at the
top of the changelog, one word: works, does not, or not tried, and for "does not" the
steps. And for each line of its known problems: true as written, or not.

**5. Ten minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: everything listed under "Known problems" in
the changelog's entry for v0.34.1 (read that list before you start); and: a part with
two bores that cross, or with a chamfer or a fillet that another cut interrupts, is
written to one decimal, and an approximate body with "about" to a few figures (by
design: the window writes only the digits it can vouch for; your hand figure should
agree to what is written); Revolve Cut has no Reverse; a Hole that leaves a part in two
pieces is not announced (a cut is); a cut reaches only one part; features cannot be
dragged to a new place in the tree; there is no spot face, no drill point, no Collinear;
a cylinder's outline cannot be picked in a sketch; Plane takes a second face only with
Shift; the question on closing does not name the document.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is lost
if you are stopped; if the write is refused, keep notes as you go and put the whole report
in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- Last evening's findings, item by item: repaired, not repaired, or repaired but, each
  with what you saw one step to the side; and the eleven things reached for: there or not.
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
three marks, how many of last evening's items are repaired, the new findings worst first in one
line each, the top five of the ranked list, the two clock times, and the path of
`report.md`.
