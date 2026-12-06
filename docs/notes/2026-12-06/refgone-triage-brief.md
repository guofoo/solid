# `refgone`, first part: why a sketch calls an edge "gone" that is on the screen (read-only diagnosis)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. A designer's session on this morning's build named this
as the worst thing they met: an everyday edit (redraw one line of a sketch; "Delete ...
only") made later sketches fail with the words "Extrude 1 edge (Arc 1 / top) is gone",
while that edge was on the screen, and eleven rows failed or waited behind them. Undo gave
everything back, so no work was lost; but design intent was, and the words were false.
**You repair nothing and commit nothing.** You find the cause, by running, and you say how
wide it is. The architect rules on the repair from your report, and the repair is then
built on a branch of its own.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md ; in
/Users/edwardtan/git/solid-new/docs/ARCHITECTURE.md what is said of lasting names (how a
face and an edge of a body are named so that a later feature finds them again) and of a
sketch's references to the part; and the designer's notes,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-10/by-hand-10.md : the block
"Hard change" and the block "Change of mind on the link" (about lines 42 to 54), and its
findings 1 and 2. Its parts are in `parts/` beside it: `link.solid` (the finished link),
`link-built.solid`, `link-redraw-broken.solid` (saved broken).

## The three cases

The link: Sketch 1 on Top is the web's outline (two circles' outer arcs, Arc 1 at the
origin and Arc 2, and two lines tangent to both); Extrude 1 makes the web, Mid Plane.
Sketch 2 and Sketch 3 are the bosses' circles, each with its centre snapped to "the centre
of the part's Extrude 1 edge (Arc 1 / top)" or "(Arc 2 / top)"; each boss is an Extrude
joined by a Union. Sketch 4, on the web's top face, is the window, with a centreline from
one rim's centre to the other's.

1. **One line redrawn.** Edit Sketch 1, select the upper tangent line, Delete ("Deleted
   Line 2 and 2 relations"), draw a Line from one arc's free end to the other's (it snaps
   "on Point 6", "on Point 7"), Tangent at both ends (the point clicked first): fully
   constrained, the same area as before. Finish Sketch: Sketch 2, Sketch 3 and Sketch 4
   fail, "Extrude 1 edge (Arc 1 / top) is gone" / "(Arc 2 / top) is gone", and Union 1,
   Union 2, both Holes, Cut 1, Fillet 1 and Chamfer 1 fail or wait. The arcs were not
   touched.
2. **"Delete Union 1 only".** On the whole link: Delete on Union 1, the bar's "Delete
   Union 1 only": Sketch 4 fails "Extrude 1 edge (Arc 1 / top) is gone" and Cut 1 waits.
   The web's rim is there, and Replace Reference onto it answers "Reference updated to
   Extrude 1 edge (Arc 1 / top)": the very name that was called gone. The bar had named
   only Hole 1 and Chamfer 1 as what would fail.
3. **A size changed.** In the "Hard change": the web sketch's large arc to dia 50 with the
   boss's circle still dia 40: "Sketch 4 failed ... Extrude 1 edge (Arc 1 / top) is gone";
   with the boss at dia 50 too it came back by itself.

## What to find, for each case

**(i)** It reproduces on the tag's build by those steps (on a copy of `link.solid`; say the
exact steps you used, on the hidden window or through the document's commands in a test
of your own in a private copy).
**(ii)** The build of the tag v0.34 does the same, or not; if not, which of the frozen
builds between them is the first that does. (Is it this batch's doing, or older?)
**(iii)** The cause, shown by running (a log line, a probe, a test in a private copy), with
file and line: **how is a sketch's reference to an edge of the part stored** (the name,
and what else: a piece, a place, a signature, the ends), **how is it found again after a
rebuild, and which step of that says "gone"** in this case. What does the body hold at
that moment under that name: no edge, one edge with different ends, several pieces?
**(iv)** The rule the code implements for finding a reference again, in two plain
sentences, and where it differs from "the edge between the same two faces, and if there
are several pieces of it, the piece nearest where it was".
**(v)** What the bar of Delete computes as "what would fail" and why Sketch 4 was not in it
(case 2).

## Then, how wide (after the three causes)

One table, built through the document's commands in a test of your own in the private
copy, on the link and on two more parts of your choosing from
`docs/notes/2026-12-06/by-hand-10/parts/` (the cover, the plate): for each sketch that
later sketches or features refer to, each of these everyday edits, and for each the rows
that fail afterwards and their words:
- delete one line and draw it again between the same ends (relations made again);
- delete one arc and draw it again;
- Trim a piece away and draw it back;
- drag a point of the outline (no curve replaced);
- add a curve to the outline (a notch: two more lines) and take it out again;
- change the feature's end (Blind to Mid Plane) or its direction;
- "Delete X only" of each Union, Cut and Hole between the sketch and what refers to it;
- suppress the same and switch it on again.
For each cell: the references that survive, those called gone while an edge between the
same two faces exists (count them), and those rightly gone (the face itself is no more).
The count that matters is the middle one.

## What you have

- A worktree for reading and for private probes: /Users/edwardtan/git/solid-new/.worktrees/fixhist (detached at the tag's
  commit; nothing is committed there and no tracked file is left changed when you finish:
  `git status --short` empty). Build there if a probe needs it (`CARGO_BUILD_JOBS=6 cargo
  build --release --offline -p solid -p solid-remote-client`); a test of your own goes in
  a private copy (`git archive HEAD` into your scratch folder, its own target).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/refgone (make it;
  copies of parts, logs, probes).
- Frozen builds, each a folder with `solid` and `solid-remote`, under
  /private/tmp/claude-501/s/283008210176/scratchpad/ : `main-bin-v0.34.1` (the tag v0.34.1);
  `reviewAB/bin-v034` (the tag v0.34); between them, in order: `main-bin-bcf42d04`,
  `main-bin-b9f1f85e`, `main-bin-c84ea8e3`, `main-bin-5cf94c13`, `main-bin-26754ccd`,
  `main-bin-bc746045`. (`main-bin` without a suffix is NOT a tag's build; do not use it.)
  An older build may refuse a newer file in words: then make the part again on that build
  by the same steps.

## Rules that are not negotiable

- The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
  drive it with the `solid-remote` beside that binary: `solid-remote N help` lists the
  commands; the scripts under `demos/` and `demos/lib/` in your worktree show how rows
  are pressed, fields typed and text read), and stopped with `solid-remote N quit`
  (confirm with pgrep that it has gone), also when a probe of yours is stuck: quit the
  app first. **The binary has no `--help`: `solid --help`, a bare `solid` or any unknown
  flag opens a real window on the owner's screen. Never start it in any other form.**
  Never kill, pkill or TaskStop a running app; never touch a `solid` process you did not
  start. Never press Open, Import STEP, Save As, Export STL or Export STEP in a window,
  and never Save a document with no path.
- **Never type `patch`** (in this shell it is an alias that fetches a package from the
  network: use `git apply`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network
  requests, no installs. `../mp/makepad`, `../mp/relax` and `../solid` are read-only.
  Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or under
  `docs/notes/`.
- If this session's permission check refuses a command, do not work round it: list the
  probe as not run and say what was refused.
- Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared with four other
  workers: one heavy run at a time, in the foreground of your own turn; never leave a run
  in the background and end your turn.
- A check that a body is exact uses the display worker's final answer. Times from `date`.
  Honest reporting: what you did not run is listed as not run. Every figure in your report
  comes from a command's own output, not from memory.

## What to hand back

Ninety minutes by the clock: the three causes first (about fifty), then the table. Write
the report to /private/tmp/claude-501/s/283008210176/scratchpad/refgone/refgone-triage.md .
Your final message, at most 350 words: for each case one block: **this batch's / v0.34 has
it** (and the first build that has it); the cause in two sentences with file and line; the
rule of (iv) in two sentences; the table's three counts; whether one cause explains all
three cases or not; what a repair would have to change, in one sentence, without building
it; and what you did not run.
