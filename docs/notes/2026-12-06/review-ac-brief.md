# Review AC: `through1` before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. You wrote none of this branch and you start without its author's context. The
branch `through1` repairs a wrong body that holds the tag of v0.34.1: a cut made Through
All ended 0.00002 mm past a small part. Its engineer says "Can this be merged: Yes". You
read it and run it and you try to break it. You fix nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the rules; "Done means" and "Checking the running app").
- Decisions N-125 and N-128 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md .
- In /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `triage-10.md` (case 1: the
  diagnosis), `through1-brief.md` (the six rulings the engineer was held to),
  `through1-handback.md` (what it says it did, and the architect's reading with the
  questions left to you).

Setup:
- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , detached at the
  branch's head `5cae727f`. Build there (`CARGO_BUILD_JOBS=6 cargo build --release
  --offline -p solid -p solid-remote-client`). The branch's work is `git log --no-merges
  main..5cae727f` (three commits; one is a merge of notes).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAC (make
  it; `probes/`, `parts/`, `runs/`).
- Frozen builds to compare with, each a folder with `solid` and `solid-remote`, under
  /private/tmp/claude-501/s/283008210176/scratchpad/ : `main-bin-bc746045` (`main`'s
  program, without this branch) and `reviewAB/bin-v034` (built from the tag v0.34).

"Clean" means: no loss of work, no wrong part or number, nothing a saved file loses or
changes. Say plainly which findings are of that kind and which are small.

## What to do, in this order (about seventy minutes by the clock)

1. **The fault, by the designer's file, on the hidden window**: on your build,
   `docs/notes/2026-12-06/by-hand-10/parts/box-throughall-23119.999.solid` (a copy) reads
   23120; on `main-bin-bc746045` 23119.999. And the cylinder of the triage, 13257.167.
2. **The repair out, in a private copy** (`git archive 5cae727f` into your scratch folder,
   its own target; put back the old reach at both places it changed): the table
   `crates/model/tests/through_ends.rs` fails. The engineer's count is 710 of 2871, by
   size 60, 96, 96, 126, 126, 126, 80 and none from 25 mm up. Yours?
3. **The table itself, read**: are its cells generated from its lists; does each assert
   the display worker's final answer, exact, the volume against a hand figure **within
   the body's own bound** (or within a tolerance of the test's own: which, and how
   wide), and that the body does not reach past the part? What exactly are the 216 cells
   "listed as not exact" (parts of 2 mm or less; a Hole across the cylinder at 0.5 and
   5000 mm): are they not exact on `main` too, and is each one's volume right as far as
   it claims? A cell that passes while asserting nothing is a finding.
4. **One step to the side, by parts of your own with hand figures** (through the
   document's commands in a test of your own in the private copy, or files on the hidden
   window): sizes the table skips (21, 22, 24 mm; 499, 501, 600 mm, where the kernel's
   tolerance changes; 60000 mm); a 5 mm part 400 mm from the origin; a stepped part and a
   part with a pocket in the exit face; a cut whose outline runs outside the part on two
   sides; Through All in both directions from a sketch on a plane in the middle; a
   slanted Up to Face (the second place changed) at three slopes; Up to Next where the
   next face is the far face (the hand-back says 235 Up to Next cells fail with the
   repair out, though only Through All and the slanted Up to Face were changed: by which
   route does an Up to Next cut meet the changed reach?). Ten parts at least.
5. **Does the new reach break anything that was right?** The reach was 1e-6 of the size
   and is now at least 0.01 mm. Two cuts Through All from opposite faces that meet; a
   Through All cut beside a wall 0.005 mm away from the exit; a second part 0.005 mm
   beyond the exit face (it must not be touched); a Through All Hole row repeated by a
   pattern; and every part under `tools/gate/parts` and `samples/` opened and saved on
   your build: the same bytes, the same volumes as `tools/gate/volumes.txt`.
6. **The kept kernel case** (`vendor/csg_brep_model/tests/kernel_faults.rs`, fault 6): that
   the commit touches no kernel source; that the test, run with `--ignored`, fails as it
   says; and what a person gets today from a Blind cut typed 20.00002 deep on the 20 mm
   box (the hand-back says exact, 23119.99912: a wrong number a person can type their
   way into; is it listed in the changelog's known problems, in true words?).
7. **Runs, once each, one at a time**: the model's whole test crate (the engineer ran
   twelve files of it); the engine's tests; `tools/gate/volumes.sh` (41 lines). And the
   **CPU time of the table alone** (`/usr/bin/time -l` on the one test binary), because
   it joins a suite that a release check runs whole.

If time runs short, 1, 2, 4 and 5 come first.

## Rules that are not negotiable

Read-only: no file edited in the worktree, nothing committed; private copies for faults
put back. To apply or reverse a diff use `git apply` / `git apply -R`: **never type
`patch`** (in this shell it is an alias that fetches a package from the network), and
never `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. `../mp/makepad`, `../mp/relax` and
`../solid` are read-only; no network requests, no installs. Offline builds with
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time, **in the foreground of your own turn: never leave a run in the background and end
your turn.** After any checkout or change of tree, rebuild before a run, and write the
binary's path and its commit at the top of every run's log.

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
drive it with the `solid-remote` beside that binary; `solid-remote N help` lists the
commands; the scripts under `demos/` and `demos/lib/` show how rows are pressed, fields
typed and text read; an earlier reviewer's driver is at
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes/w.py`, to copy and
adapt), and stopped with `solid-remote N quit` (confirm with pgrep that it has gone),
**also when a probe of yours is stuck: quit the app first.** **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form** (the two `--export-*` forms are
allowed but you do not need them). Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As,
Export STL or Export STEP in a window, and **never Save a document with no path: check
that the title shows a file's name before any Save.** Build nothing and change nothing
in the shared checkout /Users/edwardtan/git/solid-new . A check that a body is exact uses
the display worker's final answer. Times from `date`. Honest reporting: a probe not run
is listed as not run.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAC/review-ac-through1.md , its
first line **"Clean"** or what holds the merge. Then the findings worst first, each with
its kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the merge or
is small, and whether `main` has it too; your count for step 2; step 3 in five lines;
your parts of steps 4 and 5 with hand figures; the runs and the table's CPU time; and
every probe you did not run, and why. Your final message: at most 300 words, the first
line the report's first line, then the findings in a line each, the counts, and the
report's path.
