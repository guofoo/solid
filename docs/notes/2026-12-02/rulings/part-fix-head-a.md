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

