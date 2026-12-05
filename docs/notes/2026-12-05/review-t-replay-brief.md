# Review T, the replay: `trim2` after its second round

For reviewer T (the same Codex session that wrote review T). The engineer of `trim2`
has answered your thirteen findings; its second hand-back says "Can this be merged:
Yes". You replay, read-only as before: you fix nothing and commit nothing.

- The rulings the round was held to (written from your report):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-round2-brief.md
- Its hand-back, with the architect's reading at the end (four things to be checked by
  you, not taken from the hand-back):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-handback-2.md
- Your own report and probes: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/
  (`review-t-trim2.md`, `review-t-probes/`, `review-t-work/`), and your scratch folder
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT .
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB : first
  `git checkout --detach 2551aba9` there (the branch's head; the round is the commits
  after `84127167`), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).

## What to do, in this order

1. **Replay your thirteen findings on the new head**, each by the probe that found it,
   on the hidden window or in a test as it was found: one line each, "gone", "still
   there" or "changed to ..." with the figure. Findings 6, 11 and 13 were ruled "say,
   repair if short, or list": say which each got, and whether the changelog's known
   problems tell the truth about it.
2. **Ruling A is the one that matters most: a file `main` opens, the branch opens the
   same.** Do not take the engineer's corpus (537 files) and table (288 sketches) on
   trust: read how the record was made (is it truly a build of `main`, and is the
   comparison of solved coordinates to 1e-9, the freedoms, the redundant list and the
   saved bytes, or of less?), then make documents of your own that are not in it (at
   least twenty: tangencies of every pairing, at an end, inside a span, with the point
   tied by Point on, by Coincident, by Midpoint; under-defined, fully defined and
   over-defined; ones drawn through the window's commands) and open each with the
   supplied build of `main`
   (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid , with its
   `solid-remote` beside it: a copy of the shared checkout's release build of
   `a8acf10d`, `main`'s last product commit; a COPY of each file, hidden) and with the branch: the same solved figures, the same
   freedoms, the same volume, the same bytes on save.
3. **The new saved kind, `tangent_at`, under file version 43**: a file that holds one,
   opened by the build of `main`: it must say the file is newer and lose nothing (the
   file on disk the same bytes afterwards). A file of version 35 opened and saved by
   the branch without a Trim: still version 35, the same bytes. Tangent with the point
   clicked first now writes the new kind: is that said anywhere a user reads, and does
   the old order still write plain Tangent?
4. **Put the faults back** the engineer says its tests catch (the old solver change;
   ruling B's meeting beyond a span; findings 7, 9, 10 and 12), each alone, in a
   private copy, and report the tests and cells that fail. One that fails nothing is a
   finding.
5. **One step to the side of this round**: what the second round wrote that the first
   did not have. At least: Trim at a touch between two round curves whose centres
   coincide or nearly (the equation "does not divide by the centre distance": show it
   at 0, 1e-12, 1e-6); a Trim, then Undo, Redo, save, reopen, at each form (a shared
   end; `tangent_at`); the cutter left whole (ruling C) when the cutter is itself
   trimmed next; the receipt's words (ruling D) against what changed, for five trims
   of your choosing.
6. **The four things the architect's reading names**: run the app's whole test crate
   (the engineer did not, after its last change); `exact_profiles` failed twice for the
   engineer on a loaded machine and passed alone: find out why, and whether it waits
   on the clock (decision N-078 forbids it; whether the fault is the branch's or
   `main`'s); `split_rounds`' changed expectation (a click at (10,0) now refused): is
   the refusal right, and are its words true; and item 3 above.
7. The runs: the model's tests with `SOLID_SKETCH_COMPARE=1`, the engine's, the app's
   whole crate, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo.

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for faults put back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`. By hand the app
is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a file, in your
scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit` (confirm with
pgrep that it has gone); never kill or pkill; never touch a `solid` process you did not
start. The demo scripts and the tests start the app their own way, and that is allowed:
run `tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in nothing.
Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and never
Save a document with no path. The build of `main` is the copy named in item 2: build
nothing and change nothing in the shared checkout, whose own binary may be rebuilt
while you work. Times from `date`.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/review-t-replay.md
(probes and parts beside it), its first line **"Clean"** (no loss of work, no wrong
part or number, nothing a saved file loses or changes) or what holds the merge. Then the
findings worst first, each with its kind (loss of work, wrong part, wrong number, wrong
behaviour, wrong words, test record), CONFIRMED or SUSPECTED, the steps and the file;
the thirteen, a line each; your documents against `main`; the faults put back; the
runs; and **every probe you did not run, and why**. Your final message: at most 300
words, the first line the report's first line, then the findings in a line each, the
counts, and the report's path.
