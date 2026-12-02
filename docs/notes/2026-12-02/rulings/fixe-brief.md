# The repairs for review E (v0.30.7)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-029, N-050,
N-076 and N-078 in docs/DECISIONS.md.

## Why

v0.30.6 repaired what a designer found by hand this morning. A reviewer who wrote none of
it then tried to break those repairs and confirmed seven faults. You repair them. The
review, with the steps of each finding, is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/review-e-repairs-of-v0.30.6.md
(read all of it: the first pass and the second), and the reviewer's throw-away tests are in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/review-e-probes/ . A probe is where
your failing test starts: each finding gets a test that fails before your repair and passes
after, kept in the place where the logic lives, and the probes that passed are worth
keeping as tests too where they cover something no test covers today (N-029).

## What must be true (the rulings; they say what, not how)

1. **A copy that changes nothing leaves the part as it was (S3).** A Mirror or a pattern
   whose copy only touches the part (a cut's copy lying in air against the face it was
   mirrored about, a boss's copy lying wholly inside the part, a copy flush against a
   face or meeting the part along an edge only) leaves the exact body exactly as it was,
   with the notice it gives today. Today the bracket becomes approximate ("about 94204 mm3"
   for 94,200.398), which locks it out of STEP export and of everything that needs an exact
   body. Mirror about the face a feature starts on is the common case. Find out with the
   probe whether this came in with v0.30.6 (the allowance on exact volumes in
   `crates/engine/src/combination.rs`) or was there before, and say which. A copy that
   does change the part and cannot be verified stays approximate and says so: every
   acceptance check of the exact path stays.
2. **"Pieces that do not touch" is said only of pieces the repeat made (S1, F3).** A part
   that was already in two pieces gets no such notice from a repeat whose copies are all
   attached; a repeat that adds a loose piece to it still gets one.
3. **A spacing or a step too small to tell the copies apart is refused like 0, in words
   (S5),** in a Sketch Row and wherever else a count and a spacing make copies (a Sketch
   Ring's angle, a feature's Linear and Circular Pattern): look at each and say what you
   found.
4. **A sketch is shown while the feature built from it has failed or is waiting (S4),** so
   that the person sees what there is to fix. It is hidden again when the feature builds.
5. **A test never stops on a clock of its own (F1).** Every wait the review lists takes its
   deadline from `tools/gate/hang-seconds` through the helpers that are there (`GATE_WAIT`),
   and waits for a fact. The test of the file lock that asserts on elapsed time asserts a
   fact instead (the Save finished, with its notice, while the other process still held the
   gate). The test of the held Recent list holds the lock until it is told to let go, not
   for twenty seconds, and asserts that the recovery copy appears while the holder is alive.
6. **The newest edits are in the recovery copy by the time a person asks to quit again
   (S2, F4).** When a Quit or a close is held because a file is being written, Solid brings
   the recovery copy up to date at once, at that first Quit. A second Quit still ends at
   once (N-078): it is the person's choice, and the copy was asked for when they first
   quit. The changelog then says exactly that.
7. **The reason a body is approximate can be read in full in the panel (S6).**
8. The two compiler warnings of today's build are gone (an unused `primary` in
   `crates/viewport/src/view.rs`, a `recent_worker` field that is never read), by using or
   removing what is unused, not by silencing the warning.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too.

## Two phases

`app/src/main.rs` is being split into modules by another engineer right now (decision
N-079). Until that lands, nobody else may change it: not its code, not its tests, not the
window's layout that lives in it.

**Phase 1, now:** everything that does not need `app/src/main.rs`: rulings 1, 2, 3 and 4,
ruling 5 in the files other than `main.rs` (`app/src/working_files/tests.rs`,
`app/src/disk/window_tests.rs`, `app/src/field_choices.rs`), and the viewport's warning.
Hand back when it is done and checked.

**Phase 2, when I tell you the split has landed** (I will resume you with a message; you
keep your context): merge `main`, then the rest: ruling 5 in the tests that the split moved
out of `main.rs`, with a test that reads the sources and fails when a test waits on a
deadline in literal seconds outside a short list of allowed places; rulings 6 and 7; the
other warning.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB , on branch `fixe`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there (two other
  engineers are at work: one splitting `app/src/main.rs`, one adding a Hole placement in
  `crates/model/src/hole.rs`, the engine's hole code and a sketch Point; stay out of those).
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/fixe

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- Commit on `fixe` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where
  a change alters them, change the script in the same commit with the smallest change and
  list it.
- The changelog: a new entry at the top of `CHANGELOG.md`,
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`, with
  one bullet per repair, written for a person who uses the app. Leave `docs/` and
  `AGENTS.md` to the architect.
- Before each hand-back, on a release build of the branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`. Report honestly: a failure is a failure,
  a skipped check is skipped.
- Timebox: about ninety minutes for phase 1. When time runs short, stop at a clean commit
  and say exactly which rulings are done.

## What to hand back after phase 1

Your final message, at most 300 words, leading with "Phase 1 can be merged: Yes" or "No"
(and if No, exactly what stands in the way). Then, per ruling: what is true now and which
test shows it; for ruling 1, the volumes, and whether the fault came in with v0.30.6; what
you found in ruling 3's other places; the files you changed; the demo scripts you changed;
the checks you ran and their results; what is left for phase 2.
