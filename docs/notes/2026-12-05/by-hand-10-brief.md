# By-hand session on Solid, the build of 2026-12-05 (v0.34.1 before its tag): the designer's tenth visit

You are a mechanical designer with ten years of SolidWorks behind you. You are trying a CAD
application called Solid by hand, as a user, and reporting what you find. Findings only: you
change nothing in the repository and fix nothing.

## Why this matters

Solid (Rust on Makepad) is built in small versions. Last evening a designer like you built
three parts on it, finished all three, worked about 45 volumes by hand and found every one
true, lost no work, and still said: "No, a SolidWorks user still needs a guide": 21 of 25
for "it does what it says", 21 of 25 for "it tells the truth" and 14 of 20 for "a
SolidWorks user needs no guide". The first thing that tripped them was a lever's web: Trim
refused to cut where a line meets a circle at a tangent point, and when it did cut it
dropped every Tangent. A Circular Pattern built at once about an axis nobody chose and
made a wrong part. "Delete ... only" was not offered where it could be taken, a failed row
lost its mark, and a fillet at the foot of a boss could not be rebuilt after a change.
Since then nothing new has been built: a day of repairs only (Trim, Circular Pattern's
axis, the fillet at a boss, repeated Holes, what Delete offers and says, and three repairs
inside the geometry kernel), each read and run by a reviewer who did not write it before it
merged. Nobody has used the result as a designer would. You are that person. The architect
will grade the product on your report, and the pass mark is 90 of 100. Be hard on it and
be exact: a finding with steps that an engineer can repeat is worth ten impressions, and
"I could not find how to" is a finding. Do not be kind because things were repaired: a
repair that works only for the case that was reported is a finding too. Check your own
arithmetic twice before you call a number wrong. When something lands in a place you did
not expect, find out where it really is before you write it down (measure it, read its
panel, look at a picture from two sides).

## What you have

- The app, a fixed build that will not change while you work: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data SOLID_LOCK_DIR=<your work folder>/locks /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
  **Never start it in any other form: it has no `--help`, and `solid --help`, `solid`
  alone or any flag it does not know opens a real window on the owner's screen that you
  cannot close.** The only other command-line forms are the two exports named in the
  rules below.
- Drive it with `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/solid-remote N <command>`. `help` lists the commands. The ones you
  need: `ui find role=static_text` (every text in the window: tree, panel, status bar),
  `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`, `ui type ...`
  for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window points for the
  view (a click with the right button opens a menu), `key ...`, `grab out=frame.png` (a
  picture of the window; look at your pictures often with the Read tool), `crash` (ends
  the app at once, as a crash would, for the recovery check), `quit`. Read two demo
  scripts to learn how clicks, fields, lists, menus, drags and waits are done:
  /Users/edwardtan/git/solid-new/.worktrees/v017/demos/v0.33.sh and v0.34.sh , and the helpers under /Users/edwardtan/git/solid-new/.worktrees/v017/demos/lib/ .
- What a user would read, for THIS build: /Users/edwardtan/git/solid-new/.worktrees/v017/README.md and the entries of
  /Users/edwardtan/git/solid-new/.worktrees/v017/CHANGELOG.md from the top down to and including v0.22 (they have a how-to per
  version; the top entry, v0.34.1, has grown since the last visit: read its sections on
  Trim, Circular Pattern's axis, Fillet and Chamfer at a boss, repeated Holes and Delete,
  and its known problems). Do not read source code or docs/ : you are a user.
- Your work folder, the only place you write:
  /private/tmp/claude-501/s/283008210176/scratchpad/tester10
  In it: `last-visit.md`, the whole report of last evening's visit with its findings and
  their steps, and `old/`, copies of the parts that visit saved (the bushing, the block,
  the lever, the plate, the clamp, the bracket, the probes). Pictures go in `pics/`, parts
  you save in `parts/`.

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
- Wait for whatever you start in the foreground of your own turn; do not leave anything
  running in the background and end your turn.
- Honest reporting: what you could not do is reported as not done, with why.

## What to do, in this order (about 100 minutes in all; read the clock with `date` at the start and at the end, and report those two times, not a feeling. Last evening's visit took 59 of its 100 minutes and left a list of things not tried: use the time)

**1. Last evening's findings, again** (about 25 minutes). `last-visit.md` has fifteen new
findings, a list of last-but-one evening's items with "repaired but" and "not tried", and
the top five things reached for. For each of the fifteen, repeat its steps (on the copy in
`old/` where it names a saved part, otherwise from new) and say: repaired, not repaired, or
repaired but. Then take each one step to the side, the way a designer would meet it next.
In particular:
- **Trim on the lever's web** (`old/lever-trim-refused.solid`, `old/lever.solid`): two
  circles, two lines tied Tangent to both, trimmed to one outline. How many clicks, in
  which orders does it work, what does the receipt say, which relations are left, is the
  sketch still fully constrained, does Extrude take it? Then change the centre distance and
  a diameter: are the lines still tangent? Drag a circle, a line's end, the tangent point.
  Then the same on a keyhole (a circle and a slot), on a belt round two unequal circles,
  on a T (a line ending on another), on three lines through one point, on a centreline
  beside a drawn line. Trim then Undo then Redo; Trim, Save, quit, reopen.
- **Circular Pattern** of a Hole on a flat face (`old/bushing.solid`): pressed, what is
  asked, what is offered as an axis (a round face? a straight edge? X, Y, Z?), what is
  built before you answer. Leave the question by Escape, by another command, by Undo.
  A pattern about an axis that tilts the copies: what is said. A copy that lands in a
  notch: the count the row states against the holes you can count.
- **Delete** (`old/bushing-built.solid`, `old/plate.solid`, `old/block-built.solid`): the
  foot Fillet and the groove of the bushing (is the grease hole still taken?); "Delete
  Union 1 only" on the plate, then the repair the window names, followed to the end with
  only the buttons that are there; "Rib 1 (failed)" through Edit Sketch and Finish with
  nothing changed; a Loft and a Sweep (what the status says went); for five more deletes
  of your choosing, read every button of the question before you press one: does each do
  what its words say, and does Undo give everything back?
- **The lever's fillet** (`old/lever-changed.solid`): web 10 to 8, boss 30 to 36: is the
  R3 fillet built, and if not, can what the window says be followed to a repair? Then R3
  to R5, to R1, to a size that cannot be.
- **Edges on the clamp** (`old/clamp.solid`): what it says of the two rims.
- **Typing "abc"** into a size; **Escape on Revolve Cut's list of axes** in an open sketch.
For each of the top five reached for last evening: there now, or not.

**2. Three parts you have not built here before, the way you would build them in
SolidWorks** (about 45 minutes). Press the command first and then pick; press Extrude,
Revolve, Revolve Cut or Hole while still in the sketch. Work out each volume by hand
first, and check it twice.
- *A connecting link.* Two bosses, 40 dia and 24 dia, 110 apart between centres, joined by
  a web whose outline is the two circles and two straight lines **tangent to both, drawn
  by clicking on the circles and then trimmed to one closed outline**, extruded 8 **Mid
  Plane**. The large boss raised to 20 thick and the small to 14, each about the middle,
  **as part of the same body**. A bore of 22 through the large boss and 12 through the
  small. A lightening window through the web: a slot 10 wide and 40 long over all, on the
  centre line, midway between the bosses, its ends round, **drawn as two arcs and two
  lines and trimmed**. A 2 mm fillet where each boss meets the web, both sides. A 1 mm
  chamfer on both rims of each bore.
- *A bearing cover.* A disc 90 dia and 10 thick with a spigot 50 dia standing 6 proud on
  one face and a bore of 30 right through. Six counterbored holes (5.5 through, 10 dia
  counterbore 5.5 deep) on a pitch circle of 72 **by one Hole and a Circular Pattern about
  the cover's own axis, chosen as you would in SolidWorks**. A flat milled on the rim: a
  cut that takes the rim back to 40 from the centre on one side, **placed so that one
  counterbore is broken by it**. Two tapped-size holes of 4.2, Blind 8, on the spigot's
  end face on a pitch circle of 40, opposite each other (a pattern of 2). A 1 mm fillet at
  the foot of the spigot.
- *A slotted base plate.* A plate 120 x 70 x 12. A step milled along one long edge: 20
  wide and 5 deep. A hole of 6.6 with a counterbore of 11 by 6.5 near a corner of the
  upper face; a **Linear Pattern** of it, 4 at 30 along the long direction, then a
  **Mirror** of the whole row across the plate's middle **so that the mirrored row lands
  on the step**. A pocket 30 x 16 and 4 deep in the middle of the upper face. Two slots
  right through, 8 wide and 24 long over all, between the pocket and the ends. A 3 mm
  fillet on the four upright corners and a 1 mm chamfer round the top.

**3. Change each part hard, and change your mind** (about 20 minutes), because design
intent is what a SolidWorks user judges by:
- Link: centres 110 to 140; large boss 40 to 50; web 8 to 6; the fillets 2 to 3. Are the
  web's sides still tangent to the circles, the window still midway, the fillets there,
  the volume your hand figure?
- Cover: disc 90 to 100 with the pitch circle to 80; the count 6 to 8; the flat to 42
  from the centre. Which counterbores are broken now, what does the row say, is the count
  it states the count you can see?
- Plate: 120 to 150 long; the pattern's spacing 30 to 36 and its count 4 to 5; the step
  20 to 30 wide. Which copies are on the step, over the pocket, off the plate? What do
  they drill and what does each row say?
- **Change your mind.** On the link: delete one tangent line of the web's sketch and draw
  it again; delete a Fillet; delete the first Extrude and read what would go, then
  cancel; "Delete ... only" wherever it is offered, and follow what the window then says.
  On the cover: delete the seed Hole of the pattern; delete the flat. On the plate:
  delete the Mirror; delete the step.
- In any part: Roll Back to before a hole, press Hole first, add it, Roll Forward; make a
  feature fail on purpose and repair it with what the window tells you; undo and redo
  through it; save, quit, reopen; edit, do not save, `crash`, start again and take the
  work back; open a second file from the recent list **while a command is waiting for a
  pick**, then press Delete in the new document: is anything of it gone?
- Export each to STEP from the command line, open the STEP file as a new document and
  compare the volume, to every digit the window shows, and the name the part arrives
  under. Open each saved part, save it again without an edit, and compare the two files
  byte for byte (`cmp`).

**4. The claims** (about 10 minutes). For each bullet of the sections on Trim, Circular
Pattern's axis, Fillet and Chamfer at a boss, and Delete in the entry for v0.34.1 at the
top of the changelog, one word: works, does not, or not tried, and for "does not" the
steps. And for each line of its known problems that you met: true as written, or not.

**5. Ten minutes of trying to confuse it** in whatever way your experience suggests.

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
Merge result: a Union joins them); Revolve Cut has no Reverse; a Hole that leaves a part
in two pieces is not announced (a cut is); a cut reaches only one part; features cannot be
dragged to a new place in the tree; there is no spot face, no drill point, no Collinear; a
cylinder's outline cannot be picked in a sketch; Plane takes a second face only with
Shift; the question on closing does not name the document.

## What to hand back

Write the whole report to `report.md` in your work folder as you go (so that nothing is
lost if you are stopped; if the write is refused, keep notes as you go in `notes.md` and
put the whole report in your final message after the digest), with:
- First line: one sentence: can a SolidWorks user use this build without a guide, yes or
  no, and what is the first thing that trips them.
- The start and end times, read from the clock.
- Last evening's fifteen findings, item by item: repaired, not repaired, or repaired but,
  each with what you saw one step to the side; and the top five reached for: there or not.
- Per part: finished or not, expected and shown volume with the closed form, what the
  hard changes did (did the design intent hold?), the STEP round trip, the tree as it
  ended.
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
three marks, how many of last evening's items are repaired, the new findings worst first
in one line each, the top five of the ranked list, the two clock times, and the path of
`report.md`.
