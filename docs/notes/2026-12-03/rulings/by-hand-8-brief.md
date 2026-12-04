# By-hand session on Solid, the build of 2026-12-03 (v0.34, on `main`): the designer's eighth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Early this morning a designer like you
built three parts on it, finished all three with every exact volume right, and still said:
"No, a SolidWorks user still needs a guide", 22 of 25 for "it does what it says", 19 of 25
for "it tells the truth" and 16 of 20 for "a SolidWorks user needs no guide". The mark for
truth fell on one thing: a diameter edit silently made a tube of a solid shaft, because a
profile clicked onto a centreline was not tied to it. Since then engineers repaired what
that visit found, reviewers found some fifty more faults in four passes and nearly all
of those are repaired too, and a new version was built: a Hole straight on a round face, Delete with
what is built on it, a Fillet's edges changed after it is made, and Revolve Cut. Each
piece was checked by its own engineer and by scripts; nobody has used the result as a
whole. You are that person. The architect will grade the product on your report, and the
pass mark is 90 of 100. Be hard on it and be exact: a finding with steps that an engineer
can repeat is worth ten impressions, and "I could not find how to" is a finding. Do not be
kind because things were repaired: a repair that works only for the case that was
reported is a finding too. Check your own arithmetic twice before you call a number
wrong. When something lands in a place you did not expect, find out where it really is
before you write it down (measure it, read its panel, look at a picture from two sides).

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
  down to and including v0.22 (they have a how-to per version; the top fifteen, v0.34 and
  v0.33.19 down to v0.33.6, are new since the last visit). Do not read source code or
  docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester8
  In it: `last-visit.md`, the whole report of this morning's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the shaft, the bracket,
  the tray, the probes). Pictures go in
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

**1. This morning's findings, again** (about 20 minutes). `last-visit.md` has seven
findings (the fifth and the seventh are lists: take each item), two items marked
"repaired, but", and a list of nine things reached for and not found. For each, repeat
its steps (on the copy in `old/` where it names a saved part, otherwise from new) and say:
repaired, not repaired, or repaired but. Then take each one step to the side, the way a
designer would meet it next. In particular:
- The shaft's diameter edit, drawn again from new as that designer drew it (corners
  clicked onto a centreline that does not pass through the origin), and on the old file
  `old/axis-drift-before.solid`, whose profile is not tied: step the diameter through a
  dozen values, among them 23, 26.5 and 33. Is the part ever hollow, does the centreline
  ever move, and is anything that moves said? The same with a radius, with the centreline
  at a slant, with two diameters.
- A point placed on a line, on a centreline, on an arc, on a circle, where two lines
  cross off the grid; a point dragged onto a curve; a fixed point dragged over a free
  line. Is what the status says before the click what the sketch holds afterwards?
- A boss, a cut and a Hole from a "(fixed)" sketch; Replace Reference to a face of the
  same part and of another part.
- The fins' base from 8 to 6 to 5 with a sketch on one piece of its top.
- A sketch on a reference plane that snaps, converts and dimensions to the part; a
  dimension to a shaft's end seen edge on; a diameter to the sketch's own axis.
- A size changed while the part is still being rebuilt, and changed back before the
  build has answered, then Save, quit, reopen: which value is in the file? Try it ten
  times, with a chamfer, a hole's diameter and an extrusion's depth.
For each thing reached for: there now, or not, and if there, whether a SolidWorks user
would find it without being told.

**2. Three parts you have not built here before, the way you would build them in
SolidWorks** (about 45 minutes). Press the command first and then pick; press Extrude,
Revolve, Revolve Cut or Hole while still in the sketch. Work out each volume by hand
first, and check it twice.
- *A sheave.* Revolved from half a profile beside a centreline, dimensioned by its
  diameters: a rim 80 dia and 16 wide; a web 6 thick in the middle of the rim's width,
  from the hub out to the rim, whose inside is 64 dia; a hub 30 dia and 30 long, one end
  flush with one side of the rim, the other end standing 14 proud of the other side; a
  bore of 12 right through. A V groove in the rim by **Revolve Cut**: 8 wide at the
  outside, 5 deep, in the middle of the rim's width. A keyway in the bore, 4 wide and 1.8
  deep measured from the bore's surface, the full length, **its depth dimensioned from
  the bore's edge**. Four lightening holes of 12 through the web on a pitch circle of 47
  (one hole and a Circular Pattern, or one point ringed: your choice, say which). Two
  set-screw holes, tapped M4, **drilled straight on the round outside of the hub's proud
  end**, 7 from the hub's free end, Up to Next into the bore: one in line with the
  keyway, one at 90 degrees to it.
- *A mounting plate.* A plate 100 x 60 x 6. Two bosses of 16 dia, 10 high, on its top,
  on the long centre line, each 20 in from a short end. A stiffening rib on the top
  between the two bosses, 4 thick and 8 high, along the centre line. A hole of 6 through
  each boss and the plate. An obround slot through the plate, 20 long over all and 6
  wide, lying along the length, centred on it, its centre 10 in from one long edge. A
  3 mm fillet on two of the plate's four upright corner edges (the two at one short end);
  then, as an afterthought, **the same Fillet given the other two corners**. A 1 mm
  chamfer round the top rim of each boss.
- *A split clamp.* A block 50 x 30 x 36 high. A bore of 20 right through the 30
  direction, its axis in the middle of the 50 width and 14 above the bottom. A slit 2
  wide from the bore straight up to the top, the full 30, in the middle of the width
  (**sketched on a plane through the middle of the block, tied to the part's edges**). A
  clamp-screw hole of 5.5 right across the 50 width, crossing the slit, 30 above the
  bottom and in the middle of the 30 depth, counterbored 10 dia and 5.5 deep on one side.
  A 1 mm chamfer on both rims of the bore.

**3. Change each part hard, and change your mind** (about 20 minutes), because design
intent is what a SolidWorks user judges by:
- Sheave: rim 80 to 100, with the web's outside following; bore 12 to 14; hub 30 to 36
  long. Is the groove still 5 deep and in the middle, the keyway still 1.8 deep from the
  bore, each set screw still 7 from the free end and into the bore, the lightening holes
  still on their circle?
- Plate: 100 to 120 long and 6 to 8 thick; bosses 10 to 14 high. Are the bosses still 20
  in from the ends, the rib still between them and on the plate, the holes through, the
  slot 10 from its edge, the four fillets there?
- Clamp: bore 20 to 24; block 36 to 40 high; width 50 to 56. Is the slit still from the
  bore to the top and in the middle, the clamp screw still 30 above the bottom and
  across the slit, its counterbore 5.5 deep?
- **Change your mind.** On the plate: select one boss and press Delete. Read what the
  window says will go; answer it each way it offers, with Undo between; then delete the
  rib alone. On the sheave: delete the feature that makes the bore; read what would go;
  cancel. On the clamp: take one chamfered rim out of the Chamfer with its Edges, then
  put it back; press Fillet, pick an edge, then press another command in its place: is
  anything built that you did not ask for? On the sheave: press Hole and click inside
  the bore or on something the Hole tool refuses, read what it says, then press Delete,
  and again with Escape before Delete: is anything gone that you did not select? The
  same after a face that Plane refuses. In Edges: click edges quickly while the part is
  still rebuilding, press Finish, and count what the Fillet then has.
- In any part: Roll Back to before a hole, add a feature, Roll Forward; make a feature
  fail on purpose (the first feature of a part, too) and see what the rest does and what
  the window shows you to repair it; undo and redo through it; save, quit, reopen; edit,
  do not save, `crash`, start again and take the work back; close with unsaved changes
  and answer the question each of the three ways.
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume, to every digit the window shows, and the name the part arrives
  under. Open each saved part, save it again without an edit, and compare the two files
  byte for byte (`cmp`).

**4. The claims** (about 10 minutes). For each bullet of the entries for v0.34, v0.33.19,
v0.33.18, v0.33.17, v0.33.16, v0.33.15, v0.33.14, v0.33.13, v0.33.12 and v0.33.10 at the
top of the changelog, one word: works, does not, or not tried, and for "does not" the
steps.

**5. Ten minutes of trying to confuse it** in whatever way your experience suggests.

## While you work, write down every time that

(a) you reach for a SolidWorks command or habit that is not here (name it as SolidWorks
does);
(b) a command is here but behaves differently enough to stop or mislead you;
(c) the geometry comes out wrong, a number is wrong, something fails or hangs, or work is
lost;
(d) you need a workaround, and what it cost.
Known, one line at most if you hit them: at the start of a rebuild some rows have no
"(checking)" yet; Delete names a Hole on a round face whenever a feature between the
face's maker and the Hole goes, and then does not offer "Delete ... only"; two solids of
one product name in a STEP file open as two rows of one name; a part drilled across a
cylinder shows its volume to two decimals, and with
six or more such holes to one (by design: the window writes only the digits it can vouch
for; your hand figure should agree to what is written); an approximate body is written
with "about" to a few figures; Edges is refused while a part is rolled back or the
feature is suppressed; Revolve Cut
has no Reverse; a cut that leaves a part in two pieces is not announced; a profile typed
as a chain keeps segment lengths (dimension the diameters yourself); features cannot be
dragged to a new place in the tree; there is no spot face; a Hole on a cone or a ball
needs a plane and a point; two holes that touch each other make the part approximate.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is lost
if you are stopped; if the write is refused, keep notes as you go and put the whole report
in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- This morning's findings, item by item, and the two "repaired, but": repaired, not
  repaired, or repaired but, each with what you saw one step to the side; and the nine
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
three marks, how many of this morning's items are repaired, the new findings worst first in one
line each, the top five of the ranked list, the two clock times, and the path of
`report.md`.
