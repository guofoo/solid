# What the README's reader found (v0.33.1)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-076, N-086,
N-087 and N-088 in docs/DECISIONS.md.

## Why

The product is graded, and its first row reads "it does what it says: every demo script
and the README's tour, on the real window, in the hands of someone who did not write it".
Last night someone followed the README to the letter for the first time since a dozen
engineers each added their lines to it. Of 104 sentences 72 were exactly as written. The
report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/readme-tour-on-v0.33.md (read
all of it). Where the README was wrong, the architect has corrected it. Where the product
was wrong, it is yours.

## What must be true (the rulings; they say what, not how)

1. **A Hole can be repeated whether or not something was built after it.** With a Fillet
   after Hole 1, Linear Pattern, Circular Pattern and Mirror of the Hole all say "For
   Linear Pattern, select a part of its own" (each in its own name). With the Fillet
   deleted they work. A Cut followed by later features did pattern. Find what differs for
   a Hole (which engine decides what may be repeated, and what it is told about a Hole
   that is not the part's last feature), and write it down in two sentences. Then a Hole,
   a Hole at the points of a sketch, and a Hole from a plane are repeated like a Cut,
   wherever they stand in the history, the repeat going where a Cut's goes; where a repeat
   truly cannot be made, the words say why and what to do, and "select a part of its own"
   is not said to someone who selected a Hole. The neighbours: the same for a Rib and a
   boss with features after them; the Hole selected by its row and by its face; while
   rolled back; a pattern of a pattern.
   **Another engineer is moving the rules of what may be mirrored and patterned out of
   `app/src/patterns.rs` into the engine tonight (branch `seam`, not yet on `main`).** Do
   this ruling last, after `git merge main` shows that `seam` has landed (its merge will
   read "Merge seam"); if it has not landed when you have done the rest, hand back without
   ruling 1 and say so.
2. **An approximate body's volume says "about" and why.** The README says: "A body the
   kernel cannot build stays as the triangle engine built it, reads 'about', and says
   why." The reader's Linear Pattern 1 row showed "volume 57031.035 mm3" with no "about",
   while its mass and its area did say "about", and no reason was shown. Yesterday evening
   the way numbers are written was changed (`crates/engine/src/digits.rs`: an exact body's
   numbers are rounded to a bound): find out whether that change dropped the word, or
   whether it was missing before on this path (a pattern of a cut that stays approximate),
   and say which. Then every number of an approximate body carries "about" in the panel,
   the status and Measure, written with the digits its triangles give and not with three
   decimals, and the build-state row says why the body is approximate, in full. Reproduce
   the reader's case first: its steps are in the report (the tour's "Try it" part, then a
   Linear Pattern of the pocket).
3. **The status says the last thing that happened.** Once a density is set on a part, its
   notes about density come before or in place of every later status message, up to 1,309
   px long with no full stops between them: "Created Linear Pattern 1" and "Depth 25 mm"
   were never shown. The status is the answer to the last thing a person did; what is
   lasting about a part (its density, its mass) belongs in the panel. After Separate body
   is ticked, the status no longer says "Extrude adds to the support body".
4. **A STEP round trip gives the same number.** The tour's Plate read 71563.183 mm3 in the
   window and 71563.157 when its exported STEP was opened again: 0.026 mm3 apart, where
   three other parts came back identical. Find the cause with that part (build it from the
   tour's steps, or use `samples/plate.solid` and the steps of "Try it"): is it the
   export, the import, or the number shown for one of them, and which face. An exact body
   exported and read back has the same volume to the digits the window writes, or the
   window writes fewer digits; never two different numbers for one body. If the cause is
   in the STEP writer or reader, repair it with a test; if it is in the kernel or its
   facade, stop at the cause and report it (see the rules).
5. **A control is named for what it is.** The button that opens a Hole's Depth list is
   named "Choose axis" (the name a screen reader and the scripts see). Go through every
   list's button (End, Kind, Size, Plane, Axis, Direction, Depth, Revolve's axis, the
   Section plane, a plane's From) and name each for its field.
6. **The README mentions what the window offers.** The reader found five things a newcomer
   needs that the README never names: Duplicate; Shaded Edges (it names only shaded and
   wireframe); Select Other; Suppress and Suppressed; Replace Reference and Release
   Reference for a sketch on a face. Also Marks, Both sides, Remove Feature and New. Try
   each on the hidden window, and add one plain sentence for each to "What it does today"
   in `README.md`, where it belongs, saying what it does for a person. Add nothing you did
   not see happen.

For every case you make work, name its neighbours and test them too. Tests where the logic
lives.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `tourfix`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tourfix
- Two other engineers are at work. One moves modelling rules out of the app into the engine
  (`app/src/patterns.rs`, `parts.rs`, `features.rs`, the engine's replies): see ruling 1.
  One repairs the sketch (a typed outline that is not over-defined, a ring of points, the
  pick under a dimension's label, a redundant dimension accepted silently, which the
  README's reader also met: leave it to them). Where you must change a file one of them
  lives in, make the smallest change and name it.
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If the cause of ruling 4 is there, stop at the
  cause, write it down with the smallest case, and hand back.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `tourfix` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: bullets under a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.1: sketch habits from the fifth by-hand session, and what the README's reader found (2026-12-03)` (create it if it is
  not there; another engineer may have: then add yours). Leave `docs/` and `AGENTS.md` to
  the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about two and a half hours. Order: 2, 3, 5, 4, 6, then 1. When time runs short,
  stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
shows it; for ruling 2, whether yesterday's change dropped "about"; for ruling 4, the
cause and both numbers after the repair; for ruling 1, the cause, or that `seam` had not
landed; the README sentences you added; the files you share with others; the demo scripts
you changed, each with its reason; what you did not do.
