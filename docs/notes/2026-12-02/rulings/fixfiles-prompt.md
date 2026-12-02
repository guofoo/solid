You are an engineer joining Solid: a SolidWorks-class 3D CAD application in Rust on Makepad,
built in small versions that a person can use. Read `AGENTS.md`, `docs/ARCHITECTURE.md` and
the top entries of `CHANGELOG.md` first. You are in a git worktree of the project on a branch
of your own, cut from `main`.

## Why you are here

Today seven engineers built eleven versions at the same time and merged them. Each was
checked by its own engineer, by twenty-five demo scripts and by about 1,200 tests. Then an
engineer who wrote none of it reviewed the geometry and the window, and a tester built three
real parts by hand. The reviewer confirmed sixteen faults that every one of those checks had
passed. Several lose a file or give a wrong part or a wrong number without a word. The
engineers who wrote that code are all in the middle of other versions, so the faults in the
areas below are yours: you did not write this code, which is the right distance for
repairing it. The whole review is in `DIR/review-b.md` and the tester's findings in
`DIR/by-hand.md`; read both. The review's line numbers are those of commit `9bfa7a3`; three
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

## Your findings: files and export

Rulings say what must be true, not how.

1. **Review finding 1 (data loss).** An export checks its destination, stages its bytes,
   and then replaces whatever is at that path, even if a valid document arrived there in
   between. Ordinary Save already checks the file its atomic exchange displaced. What must
   be true: an export, STL or STEP, from the window or the command line, never destroys a
   file it did not look at. If something else is at the destination when the bytes are
   published, that something survives and the export says so.
2. **Review finding 5 (a wrong file written).** The bytes are prepared, the system's file
   panel is open, a feature that was pending commits, the person chooses a destination, and
   the export reports success for a body list that is no longer the document. What must be
   true: what is written is the document as it is when it is written. If the document
   changed after the bytes were prepared, they are prepared again before anything is
   written, and the status says what was exported. The same for both formats, and for the
   Save family if it has the same shape.
3. **Review finding 13.** Save As onto a document that another running copy of Solid holds
   goes straight to replacement. What must be true: it warns as Open does, in the window,
   before anything is replaced, and offers to go on or not.
4. **Review finding 14.** If the lock registry in the temporary directory is broken (a
   file where the directory should be, no permission), a person cannot open a file or use
   Save As anywhere. What must be true: the lock is a courtesy. When it cannot be taken or
   read, Solid says once that it cannot tell whether the file is open elsewhere, and
   opening and saving go on. A person can never be shut out of saving their work.
5. **Review finding 15.** A Save through a symbolic link whose target does not exist yet
   leaves the lease under the link's own name, so a second copy opens the new target with
   no warning. What must be true: after any write, the lease is under the file's real
   identity.
6. **From the by-hand session.** When Save is refused because the file changed on disk, the
   only way on is Save As. What must be true: the person is offered, in the window, the
   three things an editor offers: write over it anyway, save under another name, or load
   what is on disk (which discards what is here, and so asks for a second press as New
   does). No system dialog.
7. The neighbours of all of these in `app/src/disk.rs`, `app/src/export.rs`, the Save,
   Save As, Open and export paths of `app/src/main.rs`, and the command line's exports:
   look for the same shapes (a check and a use with a gap between them; a path taken as
   the identity of a file; a failure of something optional that stops something required).

`demos/v0.19.sh` plays the open warning and `demos/manual/dialogs.sh` the panels with
substitute replies: extend them for 3 and 6. Never press Open, Save As or an Export button
on a real window in your checks: use the synthetic replies the tests already use.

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
- Builds are offline, and eight other agents are building on this machine at the same time:
  use `CARGO_BUILD_JOBS=4`. Your `target/` folder starts as a copy of the main checkout's, so
  the platform's crates are already built.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixfiles
