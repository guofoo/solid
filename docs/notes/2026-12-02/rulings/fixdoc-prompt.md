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

## Your findings: reference planes and sketches on faces (review of the document)

Numbers are the review's. Rulings say what must be true, not how.

- **1 (a crash with unsaved work).** Two reference planes selected, Loft or Sweep: a panic
  on the UI thread. What must be true: no selection can make a command panic. Every command
  that takes sketches refuses anything else with words. Look at every `unwrap`, `expect`
  and index in the command paths that a selection can reach, not only these two.
- **2 (a file that cannot be reopened).** A file whose sketch is attached to a body that is
  missing; a new item is given that body's id and comes to own the sketch that refers to
  it; Save writes a cycle that Open then refuses. What must be true: every file Solid
  writes, Solid opens. An id that anything in the document still refers to is never given
  to a new item. And Save never writes what Open would refuse: check it before the file is
  replaced, and refuse with words if it would.
- **3 (a file that cannot be reopened).** A plane whose face name is ambiguous (the top of
  an extrusion with two outlines, without saying which): Open accepts it and clears the
  name; Save writes a plane with no name; the next Open refuses the file. Same rule as 2:
  what Open has accepted, Save writes in a form that Open accepts again.
- **5 (a wrong part).** Duplicate of a part with a boss sketched on a plane that was made
  from that part's face: the copy's sketch still goes through the original's plane, and the
  copy's boss stays behind when the copy is moved. What must be true: a copy of a part is
  whole by itself: everything inside it that refers to something inside the original
  refers to the copy's own (planes, attached sketches, named edges and faces of patterns
  and mirrors, references of v0.22's sketches). A reference to something outside the part
  still points outside.
- **7 (a wrong place).** X = 100 typed on a part of its own that was extruded from a sketch
  on a plane 20 above Top: the number is stored and the part does not move. What must be
  true: a part's Position moves the part by that much, whatever it was made on.
- **9.** A new Box is placed so that it overlaps a part made on an offset plane: the
  automatic placement reads the sketch's base frame and misses the plane's distance. What
  must be true: a new primitive is placed clear of what is there, wherever that was made.
- **10.** Separate body is ticked on a sketch on a plane; Use Pick puts the sketch on a
  face; the tick is lost and the next Extrude joins the body. What must be true: Use Pick
  changes where a sketch is, and nothing else about it.
- **14.** A plane on the top of a box that also has a hole drilled elsewhere on that top;
  the Hole is removed; the box and its top are still there, but the plane says "the top of
  Box 1 is gone". What must be true: removing or deleting a feature carries over every
  reference that still has a target, of every kind, not only direct sketch attachments.
- **15.** A Loft between a section on a face and a section on a base plane fails or builds
  depending on which is first. What must be true: the order of sections in a Loft or a
  Sweep's inputs does not decide whether their planes can be found.
- **The neighbours:** v0.22 added a third kind of reference since the review (a sketch's
  converted edges, points and dimensions to its body): put every one of the cases above to
  it as well (duplicate, remove a feature under it, an id reused, a file with a missing
  target, Use Pick).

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
