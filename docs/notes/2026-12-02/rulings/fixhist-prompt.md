You are an engineer joining Solid: a SolidWorks-class 3D CAD application in Rust on Makepad,
built in small versions that a person can use. Read `AGENTS.md`, `docs/ARCHITECTURE.md` and
the top entries of `CHANGELOG.md` first. You are in a git worktree of the project on a branch
of your own, cut from `main`.

## Why you are here

Today seven engineers built eleven versions at the same time and merged them. Each was
checked by its own engineer, by twenty-five demo scripts and by about 1,200 tests. Then an
engineer who wrote none of it reviewed the geometry and the window, and a tester built three
real parts by hand. Two reviewers confirmed thirty-four faults that every one of those checks had
passed. Several lose a file or give a wrong part or a wrong number without a word. The
engineers who wrote that code are all in the middle of other versions, so the faults in the
areas below are yours: you did not write this code, which is the right distance for
repairing it. The review of the document is in `DIR/review-a.md`, the review of the geometry and the window in `DIR/review-b.md`, and the tester's findings in
`DIR/by-hand.md`; read all three. The reviews' line numbers are those of commit `9bfa7a3`; three
versions have landed since (v0.22, v0.23, v0.25), so find each thing as it is now.

## How to repair

- **Reproduce first.** For each finding, a test that fails for the reviewer's scenario (or
  the scenario on the hidden window, if that is the only way), before you change anything.
  The review's last section lists the tests it would write.
- **Then the neighbours.** Three earlier reviews found that a fix covered the reviewer's
  exact case and not the one beside it. For every repair, name the same fault one step to
  the side (the sibling path, the other command, the other file kind, the other sign) and
  test that too. Say what you looked at and found sound.
- **One commit per finding**, with its tests. Do not add a feature nobody asked for; nothing
  a build produces is stored in the document; no kernel type in `app`, `viewport` or
  `model`; modelling rules belong in `model` or `engine`, not in `app`.
- Words a person sees stay as they are wherever a demo script or the changelog quotes them;
  where a ruling below changes them, search `demos/` and change the script in the same
  commit, with the smallest change, and list each.
- Other engineers are in these files right now, on other branches: a second round of audit
  repairs (`app/src/main.rs` where a change of selection is handled, `app/src/combine.rs`,
  `app/src/replacement.rs`, the section worker, the engine's worker), STEP import
  (`app/src/main.rs`, a new reader beside `crates/engine`'s STEP writer), the tree
  (`app/src/object_list.rs`, `app/src/parts.rs`, rows and menus), hole kinds and ribs, the
  sketch's speed. Keep each repair as local as it can be, and name every shared file you
  change in your hand-back, so that the merge is no surprise.
- A changelog entry at the top of `CHANGELOG.md` titled `## Fix release (number given at
  the merge)`, in the style of the entries there: what was wrong in a person's words, what
  is true now. Lines of the README or `docs/ARCHITECTURE.md` only where a repair makes them
  untrue. Leave `docs/ROADMAP.md`, `docs/DECISIONS.md` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of your branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`. The machine is busy with eight other
  builds: a step that times out under load is run again when it is quieter and reported as
  that; any other failure is a failure.
- Timebox: about two hours. Take the findings in the order given; when time runs short,
  stop, and say exactly which are done and which are not.
- Your hand-back is your last message and a copy in `DIR/report.md`. **Lead it with: "Can
  this be merged: Yes" or "No", and if No, exactly what stands in the way.** Then one
  paragraph per finding: what was wrong, what is true now, which test shows it, which
  neighbours you tested.

Four more engineers are repairing other findings at the same time as you, each on a branch
of its own: files and export; the view, fields, Measure and mass; and the two lists below
(you have one of them). Stay inside your list.

## Your findings: history, outlines and density (review of the document)

Numbers are the review's. Rulings say what must be true, not how.

- **4 (a wrong part, silently).** A 40 by 20 rectangle with a round hole of radius 2,
  extruded 10. One outside side is deleted in the sketch. The part becomes a plug the size
  of the former hole (125.664 mm3 where there were 7,874.336), and the build succeeds: the
  circle that was a hole is now the only closed outline. What must be true: an outline that
  was a hole in another never becomes material because the outer one was opened. A sketch
  whose outer outline is open is open; the feature fails as v0.17 says ("no closed
  outline"), the last good body stays, and closing it brings the plate back with its hole.
  The neighbours: an island inside a hole; two outlines of which one is opened; a slot.
- **6 (a wait that never ends).** A circle extruded from a sketch on a plane 20 above Top; a
  later Hole made to miss; the Fillet above it selected: the window stays at "Checking
  feature history" for ever. The recovery asks for a recipe that the base-plane sketch
  cannot give and returns without an answer. What must be true: every request for a build
  gets an answer, a result or a reason, on every path; nothing the window waits for can go
  unanswered. Look for every early return in the history worker and its callers.
- **8.** Opposite sides of a rectangle deleted and each remaining side closed into a
  triangle: whichever is closed first takes the old cap's name, so a feature on the old top
  follows the order of drawing. What must be true: when one outline becomes two and it
  cannot be told which is the old one, neither is: both are new, and a feature on the old
  face says its face is gone and asks for a pick (N-042, N-049).
- **11 (a wrong mass).** A part's density set to 7.85; its Hole removed; the box that is
  left shows density 1. What must be true: a part has one density, and it stays with the
  part through every edit that keeps the part: removing or deleting a feature, a new
  feature on top, roll back and forward, undo and redo. (Another engineer is making a
  combination state whose density it takes; this is the other half.)
- **12.** A separate boss on the top face of a holed box; the Hole made to miss; the box
  recovers without its hole but the boss waits for its sketch. What must be true: when a
  failed feature passes its body on (N-050), everything that refers to that body is rebuilt
  on it, in other parts too.
- **13.** A box mirrored across a plane that belongs to a second part, with Keep Original;
  the second part deleted: the mirror loses its plane and the original box goes with it;
  a Fillet above waits. What must be true: a mirror or pattern that fails passes on what it
  would have kept (the original, when Keep Original is on), like every other failed
  feature.
- **16.** Rolled back to before a Cut, with the stock shown still selected; Shift-select a
  separate tool; Union: refused with "Box 1 is part of Cut 1". What must be true: Union,
  Cut and Intersect made while rolled back go in at that place, by the same one operation
  that wraps the body shown for every other command.
- **17 (a number that is not the picture).** Rolled back to before a Cut; its cylinder tool
  selected in the tree: the panel shows the tool's volume though the window shows the
  stock without the cut. What must be true: everything that belongs to a rolled-back
  feature is marked rolled back, and nothing the panel shows belongs to something the
  window does not show.
- **18.** A Mirror of a Hole is suppressed and the Hole has failed: the export's list of
  what is not in the file blames the Mirror too. What must be true: a suppressed feature is
  never reported as failed.
- **The neighbours** of 6, 12 and 13 together: go through every kind of feature and ask
  what it passes on when it fails, and what refers to it from outside its own part.

The engineer who built History is, at this moment, changing how the tree is shown
(`app/src/object_list.rs`, `app/src/parts.rs`, `app/src/history.rs` for rows and menus) on
another branch. Keep your changes to the evaluation in `crates/model/src/document/history.rs`
and to what `app/src/history.rs` and `app/src/combine.rs` ask of it, and name each line of
`app` you had to change.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in DIR (your scratch and report folder, path at the end).
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: read them if you must, never write there.
- No network requests of any kind. No installs. No external crates.
- Start the app only with its window hidden:
  `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file>` (it prints
  `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or pkill.
  Never press Open, Save As or an Export button on a real window (they open the system's file
  panel on the owner's screen), and never Save a document that has no path. Leave no process
  behind when you finish.
- Commit on your branch only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- Builds are offline, and ten other agents are building on this machine at the same time:
  use `CARGO_BUILD_JOBS=4`. Your `target/` folder starts as a copy of the main checkout's, so
  the platform's crates are already built.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixhist
