# Review AG: `refgone` (a sketch or a Fillet does not call an edge "gone" that is there; decision N-135)

(Sent at 16:34.)

To a fresh reviewer. You are a reviewing engineer on "Solid", a SolidWorks-class 3D CAD
application in Rust on the Makepad framework. You wrote none of this code and start
without its author's context. A repair is reviewed on its branch before it merges
(decision N-101); a review is **clean** when it confirms no loss of work, no wrong part
or number and no false sentence. You change and commit nothing in the repository: you
read, run and try to break. What you find goes back to the engineer.

This repair changes how a feature finds an edge it refers to. Its risk is not a crash:
it is **a feature that lands silently on another edge**. That is what you hunt.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md (the paragraphs on reviews, "Done
means" and "Checking the running app"); decision **N-135** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md (the rule, six points: it is the claim);
then, in /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `refgone-triage.md` (the
diagnosis: three cases of the designer, 71 cells), `refgone-brief.md` (what was asked),
`refgone-handback.md` (round 1), then `refgone-round2.md` and `refgone-handback-2.md`
(round 2: decisions **N-142**, points 1 and 3, and **N-146**, which withdrew N-143; what
the engineer says was done, what it changed in a test of an earlier review, and what it
lists as left).

## What you have

- Your worktree, detached at the branch's head `334ce732`:
  /Users/edwardtan/git/solid-new/.worktrees/audit . Read there; build there
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`);
  leave `git status --short` empty. The change is `git diff main...334ce732`.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAG (it
  exists): private copies (`git archive HEAD` there, its own target) for putting the
  repair back out, logs, parts, pictures.
- The build before the change, frozen (the tag v0.34.1):
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 (`solid`,
  `solid-remote`).
- The designer's parts: `by-hand-10/parts/` and `by-hand-11/parts/` in the notes folder
  of each day (`link.solid`, `link-redraw.solid` saved broken, the hinge). Work on
  copies in your scratch folder.

## What is asked, in this order

1. **The designer's three cases on the hidden window**, first on the frozen build so
   that you have seen the fault, then on this head, by the steps in `refgone-triage.md`
   (the link's tangent line deleted and redrawn; the second case; the third): every row
   of the tree, the status word for word, and the volume against the link's 58163.491.
2. **The repair put back out** in a private copy: the engineer's table must fail. Count
   the failing cells yourself. The engineer's counts: with N-135 out, 11 of the 96 cells;
   with N-142's point 1 out, 2 of the 96 and 2 other tests; with its point 3 out, 2 cells
   of the delete table (106 cells).
3. **The hazard N-135 was written for.** Two pieces of one edge between faces A and B (a
   hole's wall crosses it); a Fillet on the left piece, whose far end is the block's end
   face; then a cut made before the Fillet (the bar rolled back, or its sketch widened)
   removes the left piece and that end face. The Fillet must be **refused, with true
   words, and must not stand on the right piece**. Build it yourself as a document, not
   from the engineer's test: look at the body (a picture, and the volume against a hand
   figure for "no fillet anywhere"). Then its neighbours, each a real document with the
   volume by hand: the cut removes the *right* piece instead; the cut removes the end
   face but leaves a shorter left piece; the hole that split the edge is deleted, so the
   edge is whole again (the Fillet should now take the whole edge or say so: which, and
   is it what the row lists?); the end face is replaced by one of another feature at the
   same place (a boss flush with it).
4. **Every reference found before is found on the same edge** (N-135, point 4). The
   engineer's evidence for this is the suites and the volumes table. Go one step
   further: for each tracked part and each part in the notes that opens, compare on the
   frozen build and on this head the edge each Fillet, Chamfer and sketch reference
   resolves to (the engineer may have left a way to print it; if not, compare what is
   built: every row's state and each part's volume to the last digit). Any part whose
   volume differs between the two builds is a finding unless a row that failed before
   now builds; list each such row.
5. **"Its own feature still makes it":** how is it decided, and can it be wrong in the
   dangerous direction (a face said to be no longer made, so that its end stops speaking
   against a wrong candidate)? Try: the maker suppressed and then switched on; the maker
   rolled back; the maker's sketch curve deleted and redrawn at the same place, and at
   another place; the maker renamed; the maker's sketch edited so the face moves but is
   still made; a face made by a Mirror or a pattern's copy.
6. **"Nearest piece" for a sketch (point 5):** can it flip between two builds of the
   same document, or between a build and a reopen? Save and reopen in the middle of
   three cells of your choosing and compare what each reference resolves to.
7. **The sentences** (gone; has split; has changed its ends): each is true in the state
   it is said in, names the edge as the tree does, and offers a repair that works when
   followed on the window.
8. **`opens_as_main`'s record:** each line the branch changed, with the engineer's
   reason; open each such file on both builds and say whether the new record is what
   this head builds and whether what it builds is right (the volume by hand where one
   can be had).
9. **One step to the side:** a Circular Pattern's axis on a split round face or rim; a
   Chamfer and a Fillet on the same edge after a redraw; two picks of one Fillet that
   now find one edge; Delete's bar ("Delete Union 1 only") on the repaired link and Undo
   of it; an edge of an imported STEP body (no feature made its faces: what do its ends
   say?).
9a. **The additions to the rule (decisions N-142 and N-146; N-143 was withdrawn and its
    click rule must not be in the code: check).**
    *A rim that became whole:* a closed candidate between a plane and a cylinder, a cone
    or a sphere is taken whatever the stored ends say. Hunt the other loop: a torus on a
    plane; a cross hole through a round shaft with a keyway cutting one rim; a boss with
    an elliptical or a spline outline; a cone's rim. Each as a real document: is a
    closed candidate ever taken that is not the curve the piece lay on?
    *The sketch's arc on a rim that became whole* keeps its extent on the circle (its
    ends turned radially onto the rim). Is it the same after a save and a reopen and
    after a second build; what do relations to its end points hold to; there and back
    (the rim cut again: the ends return to the corners)?
    *Case 1 after a redraw:* exactly one row fails (Fillet 1, "has split"); the
    replacement of its pick on the window repairs it and the volume is the link's.
    *Delete's bar:* the cells where the bar and the build differ, in both directions,
    counted by you.
9b. **A test of an earlier review changed** (review J's finding 14, in the model's
    `delete_references`): it held that the bar names a Chamfer when the cutter that makes
    its edge's end face is deleted; N-142 (3) withdraws that. The new test says the bar
    names nothing and the Chamfer then builds on the whole edge at 23980 mm3 (40·20·30 −
    20). Make that document yourself: is the part after the delete right, and is there a
    neighbour where the bar now names nothing and a row fails?
    **The engineer's own unrepaired note:** the Edges panel's status says "is gone" of an
    edge whose row says "has split". Give the steps and the words; look for the same
    false word anywhere else a lost edge is spoken of (the status, the row, the panel,
    Delete's bar, a sketch's reference).
10. **Runs** (one at a time, in the foreground of your own turn, each written whole to a
    log with the commit at its top; the machine is shared with four other workers):
    **first the app's whole test crate** (`CARGO_BUILD_JOBS=6 cargo test --release
    --offline -p solid`): the engineer did not run it, and the app's own tests read the
    engine's edge matching and the model's bar. If a test fails, say which, with its last
    lines, in your report's first lines. Then the
    new table; the model's `opens_as_main` and `sketch_file_roundtrip`; the engine's
    tests of names and bindings. Do not repeat the whole suites, the volumes table or
    the demos the engineer ran on this head unless a finding needs it; say which you
    relied on.

## Rules that are not negotiable

The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
file, or a new path, in your scratch folder> > app.log 2>&1 &` (it prints
`[makepad-remote] pid=N`; drive it with the `solid-remote` beside that binary:
`solid-remote N help` lists the commands; `demos/lib/` in your worktree shows how fields
are typed, the pointer moved and text read), and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone). **The binary has no `--help`: `solid --help`, a
bare `solid` or any unknown flag opens a real window on the owner's screen. Never start
it in any other form.** Never kill, pkill or TaskStop a running app; never touch a
`solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path.

**Never type `patch`** (in this shell it is an alias that fetches a package from the
network: use `git apply` / `git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`.
No network requests, no installs. `../mp/makepad`, `../mp/relax` and `../solid` are
read-only. Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or
under `docs/notes/`. Offline builds with `CARGO_BUILD_JOBS=6`. If this session's
permission check refuses a command, do not work round it: list the probe as not run and
say what was refused. If the architect says "stand still", finish the command you are in
and start no build, test or app until "go on". Times from `date`. Every figure in your
report comes from a command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/review-ag-refgone.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: the
three cases before and after (rows, status, volume); the count with the repair out; the
hazard and its neighbours, each with its volume against the hand figure; any reference
that resolves to another edge than before; findings worst first, each with steps an
engineer can repeat and the saved file; the runs with counts; what you did not run.
