# Review Z, second part: `exact2a` before its merge (read-only)

To reviewer Z. You reviewed `exact2` at `5d48141f` (`../2026-12-05/review-z-exact2.md`: not
clean, five findings). Its engineer answered your findings 1, 3 and 4 in three commits; the
answer to finding 2 (the filter of a refusal's list) is a second piece that is held back and
is **not** in this branch (decision N-126). The branch `exact2a` is the repair without the
filter, merged with `main` (which now holds `trim2`, `delete4`, `holes6`), and two fixes the
merge needed. Its engineer says "Can this be merged: Yes" at `798c311f`. You wrote none of
it. Replay, read what is new, try to break it. You fix nothing and commit nothing.

Read first: `exact2a-handback.md` in this folder (the hand-back and the architect's reading,
with three things asked of you), `exact2-filter-answers.md` beside it, and decisions N-119,
N-122 and N-126 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md .

Setup:
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB is now detached at
  `798c311f`. **Rebuild before any run** (`CARGO_BUILD_JOBS=6 cargo build --release
  --offline -p solid -p solid-remote-client`), and write the binary's path and commit at
  the top of every log. What is new since you read it: `git log --no-merges
  8899bf6a..798c311f` and the merge `45e95bb1` itself (`git show 45e95bb1` for the
  conflicts' resolution).
- Your scratch folder stays /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ ; make
  a new private copy of the head there (`git archive 798c311f`, its own target) for faults
  put back and probes of your own.
- `main`'s program to compare with: the frozen build
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/ ; for a model-level
  probe, a `git archive` of `main` (`bc746045`) with its own target.

"Clean" means: no loss of work, no wrong part or number, nothing a saved file loses or
changes beyond what the branch lists (sketch pose numbers within 1e-6 mm, listed line by
line), and no sentence that became false.

## What to do, in this order (about seventy-five minutes by the clock)

1. **Your findings replayed on `798c311f`.** (1) `legacy7.solid` and a version-7 file of
   each of two more kinds: opens clean, no sentence, on the window. (3) Ruling 2 taken
   out in the private copy: which test fails now? (4) Ruling 1 taken out: does the corpus
   test (`e534f539`) fail now, and does it count what it says (every equality stored as
   two numbers, by kind, before and after)? (2) The channel's 12- refusal: the filter is
   not here, and the hand-back says `fully-fixed-edits.tsv` and `dimensions.rs` are
   `main`'s. So what does that refusal name on this head: `main`'s sentence, or still
   "Length 7"? If a false sentence remains with the test's expectation unchanged, say how
   the test passes.
2. **The merge's conflict of substance** (`crates/engine/src/sketch/solver.rs`: `main`'s
   `Rows`, one relation giving several rows, met the branch's `build_merged`): read the
   resolution. Does every caller of the merged rows count and name rows as `trim2` needs
   (Tangent at a point gives two rows: the refusal's list, the freedom count, the
   "redundant" test)? Run `trim2`'s tables (`holds_table`, its Trim cells, the
   opens-as-main record) and say the counts. Put `trim2`'s own known faults back in the
   private copy where its tests name them (two of your choosing) and see its tests fail
   on this head as they do on `main`.
3. **`798c311f` changes the program after the merge**: an edit that reached the floor with
   its holds kept still (an edit's anchors, a dragged point) now settles once more
   without them. Three questions.
   (a) *Cost, in counts* (decision N-078: no seconds): the solver's work (settles, solver
   steps, whichever counter the engine has; say which) for one relation added, one size
   typed, one Trim and one tick of a drag, on the channel's 291-row sketch and on a
   20-row sketch, on `main` and on this head. Relations, Trims and drags are solved on
   the UI thread today: a cost that doubles there is a finding (say the factor).
   (b) *What the second settle moves*: over `trim2`'s holds table and twenty edits of your
   own with anchors (a dragged point; a size typed with one end held), the largest move
   of a held point and of any other point between the two settles. A dragged point that
   leaves the cursor by more than the tolerance, or an anchor that moves visibly, is a
   finding.
   (c) *With the change out*, the one cell fails (the engineer says so): confirm, and say
   whether any other cell of any table fails.
4. **A test of `trim2`'s was loosened** (`crates/model/tests/old_files/mod.rs`: the cells
   under `fixtures/opens-as-main/` are now "old files", held to their own text within
   1e-6 instead of to their bytes): is it only those 12 cells; how far does each move
   (the largest, and in which number); does the rule "a save of this build reopens as its
   own bytes" still hold for a file this build writes (make five with Trim and Tangent at
   a point, save, reopen, save)?
5. **The corpus list** (`exact2-corpus.tsv`: 247 lines in 84 of 537 files; largest move
   1.98e-7 mm): take a line off (fails?); change a recorded number by 2e-6 (fails?); ten
   files of your choosing opened and saved on both builds, the body's volume and the
   exact flag the same on both (a sketch pose that moves by 2e-7 must not change a body's
   digits as the window writes them: say for each of the seven volume lines that changed
   (`git diff main...798c311f -- tools/gate/volumes.txt`) which figure is nearer the hand
   figure, and for the pillows why 74 edges for 76).
6. **The link's R2 fillet** (`docs/notes/2026-12-06/by-hand-10/parts/link-r2-fails.solid`,
   a copy): on the frozen `main` the designer had the 2 mm boss fillet refused; the
   engineer says this head builds it exact at 58287.470977 mm3 against the designer's
   hand figure 58287.464. Work the hand figure again from the part's sizes (say the
   formula) to nine digits. Which is right? What does the hidden window write for it on
   this head, exact or not, and how many digits? A body that says exact and is 0.007 mm3
   from the true figure is a finding that holds the merge; a hand figure rounded too
   soon is not.
7. **One step to the side**: your `rz_probe` over the tracked corpus again on this head
   against `main` (the 676 files of your first run, plus the files `main` gained since:
   `docs/notes/2026-12-06/`): a file marked changed on opening, a sentence on opening, a
   body whose written digits differ, a refusal sentence that differs: each listed.
8. **Runs, once each, one at a time**: the model's whole test crate, then again with
   `SOLID_SKETCH_COMPARE=1`; the engine's tests; `tools/gate/volumes.sh` (39 lines).

If time runs short, 1, 2, 3 and 6 come first.

## Rules that are not negotiable (as in your first brief, all of them)

Read-only: no file edited in the worktree, nothing committed; private copies for faults
put back and probes. `git apply` / `git apply -R` for a diff: **never type `patch`** (in
this shell it is an alias that fetches a package from the network), and never `log`, `ni`,
`ns`, `nrb`, `nrd`, `myip`. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared with four other workers: one heavy run at a time, **in the foreground of your own
turn: never leave a run in the background and end your turn.**

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone), **also when a probe of yours is stuck: quit the app
first.** **The binary has no `--help`: `solid --help`, a bare `solid` or any unknown flag
opens a real window on the owner's screen. Never start it in any other form.** Never kill,
pkill or TaskStop a running app; never touch a `solid` process you did not start. Never
press Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path (check that the title shows a file's name before any Save). If the
session's permission check refuses a command, do not work round it: list the probe as not
run. Build nothing and change nothing in the shared checkout
/Users/edwardtan/git/solid-new . A check that a body is exact uses the display worker's
final answer. Times from `date`. Honest reporting: a probe not run is listed as not run.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z2-exact2a.md , its first
line **"Clean"** or what holds the merge. Then the findings worst first, each with its
kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the merge or is
small, and whether `main` has it too; the replay of your five findings; the counts of
step 3 in a table; the moves of steps 3(b) and 4; the hand figure of step 6 with its
formula; the runs; and every probe you did not run, and why. Your final message: at most
300 words, the first line the report's first line, then the findings in a line each, the
counts, and the report's path.
