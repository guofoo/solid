# Review E: the repairs of v0.30.6, read by someone who did not write them

You are reviewing code for "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. It is built MVP-style: small versions a person can use.

This morning a designer built three parts on it by hand and found twelve faults. Eight
branches repaired them. Each branch was begun by one engineer, who was stopped part-way, and
finished by a second who had to work out what the first had meant; two of the eight then
went through a merge round with conflicts of substance in `app/src/main.rs`. They are all on
`main` now:

- `bh3measure`: Measure between the axes of two holes (two lines within 1e-8 rad are parallel).
- `bh3refs`: a dimension on a part's own edge is a reference and never drives (N-075); a
  sketch that follows a part that grows (the whole slot is carried along before solving);
  Centre on a Hole is a kept relation, file version 29 (N-074); Hole From two edges while
  rolled back; a snap that says "Snapped to the part" keeps its relation.
- `bh3ends`: Up to Next on a body with round faces elsewhere; Mirror waits for its plane
  (N-076) and says when a copy adds nothing or stands loose; a cut or a boss that changes
  nothing says so (an allowance of 0.0005 mm3 on the exact volumes); a Save, Do Not Save or
  Cancel prompt when a window with unsaved changes is closed (`app/src/close_prompt.rs`).
- `fixwaits`: Solid does not exit while a file is being written; a second Quit ends at once
  and keeps the recovery copy; the Recent list on a thread of its own; the wait at the
  file-lock registry stays two seconds (N-078).
- `bh3sketch`: several values in one field with spaces or commas; Sketch Mirror about an
  axis or any line picked last; a typed length and angle while drawing a Line; named fields
  for a Sketch Row and Ring.
- `bh3rib`: an exact Rib over a fillet, a chamfer, a boss or a drafted wall (a prism cut by
  the part's own faces, refused unless only the expected faces remain); under an approximate
  Rib, the faces and edges it did not touch take their names from the exact body below.
- `bh3ui`: fields whose value is one of a few words are lists (N-077,
  `app/src/field_choices.rs`); Select Other on the right button, and hidden edges picked in
  Wireframe; a sketch that a feature was built from is hidden until its row is selected.
- `fixload`: every wait in a test or a demo script takes its deadline from
  `tools/gate/hang-seconds`; under test the exact build's wall-clock watchdog waits that long
  (`work_time.rs`), through a cargo runner that sets a variable for test binaries only.

I am the architect. Thirty demo scripts and about 1,560 tests pass on the merged tree. That
is exactly the state in which four earlier reviews found 52 faults. I want that look from
you, in **about sixty minutes, the worst first**: what loses a person's work or a file, what
silently makes a wrong part or shows a wrong number, what hangs or crashes, what a merge
quietly dropped, and above all **which of these repairs works only for the case that was
reported**. Try to break each one: take it one step to the side (the other pick order, a
second feature after it, the same on a rolled-back part, an old file, a large part, a tiny
one, two windows, a slow disk).

Form your own view from the code, not from what its comments, tests, reports or changelog
claim.

## Where things are

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB , on branch `reviewE`, cut
  from `main` at the commit that holds all of the above. Work only there.
- README.md, AGENTS.md, docs/ARCHITECTURE.md, docs/DECISIONS.md (N-074 to N-078), and the top
  entry of CHANGELOG.md. Read these first, quickly.
- `git log --oneline --merges v0.30.5..HEAD` shows the merges;
  `git diff v0.30.5..HEAD --stat -- crates app tools demos .cargo` the size of it. Review
  what that diff touches, and the code it leans on. Do not review the kernel under
  `vendor/csg_brep`.
- The platform is Makepad at ../mp/makepad (read-only; never edit it).
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewE

## Rules that are not negotiable

- This is a read-only review of the product code. Change no file under `crates/*/src`,
  `app/src`, `vendor`, `demos`, `tools` or `docs`, and commit nothing. You may add throw-away
  test files to prove a finding (keep a copy of each in your scratch folder, say where it
  is, and remove it from the worktree before you finish, so that `git status` is clean).
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- To prove a finding on the real app, start it only with its window hidden and private
  folders: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`), drive it as the demo scripts do, and stop it with
  `./target/release/solid-remote N quit`. Confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path: each raises a native panel on the owner's screen.
- The main checkout and every other folder under /Users/edwardtan/git/solid-new/.worktrees/
  belong to others: never write there, and do not read other agents' scratch folders.

## What I want back

Write the review to `review-e.md` in your scratch folder, with:
1. Findings, most severe first. For each: file and line, what is wrong, and a concrete
   scenario (what the user does, what happens instead of what should). Mark each CONFIRMED
   (you showed it with a test or on the window, or can show it from the code beyond doubt)
   or SUSPECTED (say what would confirm it). Say which repair it belongs to, or which merge.
   Severity: data loss or corruption, crash or hang, wrong geometry or wrong numbers shown,
   wrong behaviour, cosmetic.
2. Places where the architecture's rules are broken: the UI thread blocked by modelling or
   file work; a kernel type reaching the model, the app or the view; the app looking inside
   a name instead of asking the engine or the document; a build changing the document,
   marking it modified or adding an undo step; modelling rules written in `app` that belong
   in `model` or `engine`; a wait in product code that ends on a clock where a fact is
   needed.
3. At most eight suggestions for tests that would catch the most likely regressions.

It is fine to say "I found nothing wrong in X". Do not pad the list, and do not report style.

Your final message is a digest in at most 350 words: how many findings by severity, each
confirmed finding in one line with its file, the suspected ones in one line each, and the
path of `review-e.md`.
