# viewsplit: `crates/viewport/src/view.rs` split by concern, as moves only

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first. This is a small,
exact job: one file of 2,228 lines is split into modules, and nothing else changes.

## Why this matters

`crates/viewport/src/view.rs` is the largest file of the product and one of the three
most often in a merge conflict: its `impl State` alone runs from line 802 to 1345, and
six engineers have edited it in four days. The architect's review of the project took
points off for it ("no file is too tangled to change"). An earlier split of the same kind
(`app/src/main.rs`, 5,523 lines to 334, as moves only, between batches) ended a run of
hard merges. No branch is open in this file tonight, which is the only time such a
split is cheap; four other workers are on the machine in other crates.

## What to do

- Split `view.rs` into modules under `crates/viewport/src/view/` (some exist already:
  `labels`, `section`, `replacement`, `parts`, `picking`, `sketch`), by concern: the draw
  shaders and their `impl`s, the camera, the scene's bodies, the state (itself by concern
  if it stays over about 500 lines: what is selected and lit, what is hovered, the
  drag, the frame), the widget's events, the widget's reference type used by the app,
  the script hook, the tests beside the logic they test.
- **Moves only.** Every item's text is unchanged but for what the move forces:
  visibility (`pub(super)`, `pub(crate)`) and `use` lines. No function is rewritten,
  renamed, merged, reordered inside, or "tidied". No behaviour changes. No public path
  changes: every path another crate uses today (`solid_viewport::view::...`) still
  resolves, by re-export where needed, so that **no file outside `crates/viewport`
  changes**. If a `live_design!`/script block or a derive forces something to stay in
  `view.rs`, leave it there and say so.
- No file of the result is over about 600 lines, `view.rs` itself well under 400.
- Prove it: a script (keep it in your scratch folder and describe it in the hand-back)
  that takes every top-level item and every method of the old file and finds its body,
  whitespace aside, in exactly one new place; it lists what it could not match, and that
  list should be only the lines the move forced.

## Checks

- `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`;
  `cargo test --release --offline -p solid-viewport` (if the package has another name,
  use it and say so); the app's whole test crate
  (`CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid --no-fail-fast`);
  `tools/gate/demos.sh` on EVERY demo (about twelve minutes; it runs each demo in a
  folder of its own with its own data and lock folders, every window hidden, and is the
  sanctioned way to run them, their command-line exports and crash checks included: run
  it against `./target/release/solid` itself, wrapped in nothing).
- A picture before and after: for three saved parts (`tools/gate/parts/` has some), the
  window's frame grabbed on the hidden window (`solid-remote N grab out=...`) built from
  `main` and from your branch, compared pixel for pixel; say if they differ and where.
  A binary of `main` is already built at
  /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid (read-only: do not
  build there).

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on a new
  branch `viewsplit` cut from `main`. Commit there (one commit, or one per module moved).
  Never edit the shared checkout /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/viewsplit

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates. Nothing under
  `vendor/` changes. Nothing outside `crates/viewport` changes; no changelog entry (a
  user sees nothing of this), no new document.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <file.solid> > app.log 2>&1 &` , always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists them). Never start it by hand any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo scripts
  and the tests start it their own way, and that is allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 200 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commit; the new files with their line counts; what the proving
script could not match, line by line; what stayed in `view.rs` and why; the tests and
demos (N of 34); the three pictures, the same or not; anything outside
`crates/viewport` that changed (there should be nothing). Timebox: about an hour.
