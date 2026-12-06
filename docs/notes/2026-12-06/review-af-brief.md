# Review AF: `sketch9` (lines drawn square stay square; a click that picks nothing says so)

To a fresh reviewer. You are a reviewing engineer on "Solid", a SolidWorks-class 3D CAD
application in Rust on the Makepad framework. You wrote none of this code and start
without its author's context. A repair is reviewed on its branch before it merges
(decision N-101); a review is **clean** when it confirms no loss of work, no wrong part
or number and no false sentence. You change and commit nothing in the repository: you
read, run and try to break. What you find goes back to the engineer.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md (the paragraphs on reviews, "Done
means" and "Checking the running app"); then, in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `sketch9-brief.md` (what was
asked: its rules B1 to B5 are the claim), `sketch9-handback.md` (what the engineer says
was done, and what it lists as left), and the designer's report
`by-hand-11/by-hand-11.md` (the paragraph "Stepped shaft", finding 2).

## What you have

- Your worktree, detached at the branch's head `616527a2`:
  /Users/edwardtan/git/solid-new/.worktrees/v017 . Read there; build there
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`);
  leave `git status --short` empty. The change is `git diff main...616527a2` (twelve
  files, all under `app/src` but the changelog).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAF (it
  exists): private copies (`git archive HEAD` there, its own target) for putting a
  repair back out, logs, parts, pictures.
- The build before the change, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5309ecaf (`solid`,
  `solid-remote`).

## What is asked, in this order

1. **The designer's own steps on the hidden window of this head**: a sketch on Front, a
   Line from the origin by typed lengths 10, 30, 5, 40, 3, 25, 12 with the pointer moved
   square each time, Return to close. The receipt word for word, the degrees of freedom,
   the area; Revolve about the horizontal axis and the volume against π · 15600. The
   same on the frozen build before the change, so that you have seen the fault.
2. **Each repair put back out** in a private copy (rule 1: a typed segment gets its
   direction; rule 2: no direction a chain already holds; the Dimension miss sentence):
   the tables must fail. Count the failing cells yourself; the engineer says 72 of 216,
   9 and 9 of 15, and 5 of 200.
3. **Rule 1's edge.** "Square" is 2 degrees (`relations::square`). Is that the same
   reach, and the same cue on the screen, as a clicked segment gets? A segment typed
   with the pointer 1 degree off: is the line drawn exactly along the axis, or drawn 1
   degree off and then pulled by its relation (does anything jump, and is the typed
   length still the length)? At 2.5 and at 5 degrees: no relation, and is that visible
   before Return? A designer who wants a line 1 degree off the horizontal: can they have
   it (the changelog must say how, or that they cannot)?
4. **Rule 2, the engineer's "left":** "a point held only partly can still be given a
   redundant direction". Make it. What does the sketch then hold (its redundant list,
   its degrees of freedom), what does the status say, and what happens at the next
   dimension or drag: a refusal for a conflict the designer did not make? Then try to
   reach a redundant or conflicting relation by drawing alone: a chain that starts on a
   fixed point and ends on another; a chain drawn onto a line that is already Horizontal;
   a chain closed onto its start by a click, by Return, by typing the last length; a
   chain between two points of the part (references); a second chain sharing an edge
   with the first; lengths typed that cannot close.
5. **Nothing stored changes** (rule 5): a sketch saved before opens as it did; no
   relation is added to a sketch that is only opened, or to a segment that is dragged,
   trimmed or mirrored. Undo of a typed chain: one step or several, and does each step
   take its relations with it?
6. **The clicks.** The engineer could not make the designer's silent relation click
   happen and says the relation tools already answer a miss. Try it yourself on the
   designer's own sketch (`by-hand-11/parts/shaft-a.solid` or the profile of step 1
   before the relations are there, on the frozen build): Horizontal and Vertical clicked
   on a line under a dimension's label, on a line lying on an axis, 3 and 6 px to the
   side, with `mouse k=click` and with down and up. Either the steps that make it
   silent, or "not reproduced in N tries" with what you tried. The 200-cell table
   claims the Select tool as its oracle: is the oracle really the Select tool's own
   pick, or a copy of the code under test?
7. **The changed expectation** (`path_tests`, the conflicting level): what it asserted,
   what it asserts now, and whether the old fault it guarded can now pass.
8. **One step to the side:** the typed chain in a sketch on a face of a turned part; on
   a plane made from a face; with the view turned so the sketch's horizontal is the
   screen's vertical; a Centre Rectangle and a Slot typed; an arc in the chain followed
   by a typed line (Tangent kept?); lengths typed with units ("0.5in") and an
   expression; a negative length; Esc in the middle of a chain.
9. **Runs** (one at a time, in the foreground of your own turn, each written whole to a
   log with the commit at its top; the machine is shared with four other workers): the
   new tests (`square_tests`, `click_table`, `path_tests`) and the model's
   `opens_as_main` and `sketch_file_roundtrip`. The engineer ran the app's whole crate
   (941 and 0, 2, 5) and the 25 sketch demos on this head: do not repeat those unless a
   finding needs it.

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
say what was refused. Times from `date`. Every figure in your report comes from a
command's own output; list every probe you did not run.

## What to hand back

About seventy-five minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch9.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: the
designer's steps before and after (receipt, freedoms, volume); the counts with each
repair out; findings worst first, each with steps an engineer can repeat and the saved
file; rule 2's "left" as you found it; the clicks (reproduced or not, in how many
tries); the runs with counts; what you did not run.
