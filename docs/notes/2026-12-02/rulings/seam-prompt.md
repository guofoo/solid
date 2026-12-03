You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. You are in a git worktree of the project, on a branch of your own, `seam`, cut
from today's `main`. Read `AGENTS.md` and `docs/ARCHITECTURE.md` first (the four crates and
the modelling interface), and decisions N-040, N-062, N-067, N-079 and N-085 in
`docs/DECISIONS.md`.

## Why

Rule 3 of this project: **through the interface. UI code reaches geometry only through
`engine`. No kernel type appears in `app` or `viewport`.** The letter of it holds: no kernel
type crosses. Its spirit does not, in a handful of places where the window's code decides a
rule of modelling, or looks inside a name or a mesh's own tables to work out what a face
is, or reads a worker's reply whose one number means three things. Each is a place where
the next engineer changes the engine and the window goes on believing the old thing. An
audit named them, two reviews added to them, and the architect's grade (20 of 100 points
for "the code can be kept: the seam holds") loses points for them. They are yours, and this
is a change that a person must not be able to see.

The evidence, each with file and line as it stood when it was written (the files have
moved since: `app/src/main.rs` was split into modules, decision N-079):
- `docs/notes/2026-12-02/audit-v0.14.5.md`, finding 7 ("The dependency rule holds, but the
  interface exposes naming, numbering and representation decisions"): `Mesh` exposes
  parallel face, edge, identity and capture arrays, and `app/src/parts.rs` decides name
  versus point and indexes them; Delete interprets incident generating faces, tool versus
  stock, and ancestry; several files interpret `named_root`; a worker's "body ID" can mean
  a cut's direction, an error or a candidate's index (`app/src/features.rs`,
  `sections.rs`), and Revolve depends on the order of successful attempts; name-to-English
  rendering exists in three places; placement and construction math is done twice (the
  parent frames walked in `features.rs`; Euler angles in `app/src/rotate.rs` and
  `crates/engine/src/placement.rs`; a slot's outline in `app/src/sketch_tools.rs` for
  display and in `crates/model/src/document/sketch/drawing.rs` for what is committed).
- `docs/notes/2026-12-02/review-e-repairs-of-v0.30.6.md`, section 2 ("Modelling rules in
  `app`: `patterns.rs` decides 'only an exact body may give a mirror or pattern reference'
  and checks face flatness on the mesh in `mirror_face`. The engine should answer these
  questions").
- `docs/notes/2026-12-02/review-f-afternoon-of-v0.31.md`, "Split, merges and architecture".

## What must be true (the rulings; they say what, not how)

1. **List first.** Every place in `app/src` and `crates/viewport/src` today that (a)
   decides a rule of modelling (what may be mirrored about what, what counts as flat, what
   a deletion means), (b) looks inside a name, or indexes a mesh's face, edge, identity or
   capture tables, to decide what something is, (c) reads a reply from a worker whose
   number or order carries a second meaning, or (d) computes geometry that the model or
   the engine also computes for the committed result. With file and line as they are now,
   and for each one sentence: what the window believes, and where the truth lives. Put the
   list in `seam-list.md` in your report folder before you change anything; it is half of
   what I want from you.
2. **Then move them behind the interface, the worst first**, each as a change of its own
   that builds and passes the tests: the window asks a question and the engine or the
   document answers it, in a type that says what it means.
   - What may be a mirror's plane or a pattern's direction, and why not, with the words a
     person reads: answered by the engine, not by `mesh.exact` and a flatness test in
     `app/src/patterns.rs`.
   - What a picked face or edge is (which feature made it, which part it is of, what it is
     called), and what Delete means for it: answered through one call that returns that,
     not by `app/src/parts.rs` indexing the mesh's tables and reading ancestry.
   - A worker's reply for each command is a type of its own for that command (a cut's
     direction is a direction, an error is an error, a candidate is a candidate), and
     Revolve no longer depends on the order in which attempts succeed.
   - One owner for turning a name into the words a person reads.
   - One owner for geometry that is both shown and committed (the slot's outline; the
     parent frames; the Euler angles): the window draws what the model would commit.
   Go as far down that list as three hours take you, in that order, and stop at a clean
   commit. Say exactly what is done and what is left.
3. **A person cannot see the difference.** The same words on the window, the same picks,
   the same files, the same volumes: every demo script passes unchanged, the table of
   volumes reads as recorded, and no test's expectation changes. A test moves with the
   code it tests; none is deleted, weakened or ignored. Where you find that the window's
   belief and the engine's truth already differ (a real fault), do not repair it in
   passing: write it in the hand-back with the smallest case that shows it.
4. **A test that holds the seam**, so that it cannot open again: one that reads the
   sources of `app/src` and `crates/viewport/src` and fails when they reach for what you
   put behind the interface (the mesh's own tables by index outside the view's drawing
   code, `named_root`, a parse of a name's text), with a short list of allowed places and
   the reason for each. `app/src/tests/clocks.rs` is a test of that kind to copy from.
5. No kernel type appears in `app`, `crates/viewport` or `crates/model`. **Change nothing
   under `vendor/`.**

## Where others are

One other engineer is at work, in the sketch: a typed outline that is not over-defined, a
ring of points, the pick under a dimension's label, zoom at the pointer
(`app/src/sketch_tools*`, `sketch_copies*`, `sketch_ui.rs`, `dimensions.rs`,
`crates/model/src/document/sketch*`). Leave the slot's outline, of the things above, until
last, and where you must change a file they are in, make the smallest change and name it.
Everything a person does in the window goes through an input queue since today
(`app/src/deferred_input.rs`): you add no new way in.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in your report folder:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/seam
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: never write there.
- No network requests of any kind. No installs. No external crates.
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`.
- Start the app only with its window hidden and folders of your own:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or
  pkill. Never press Open, Import STEP, Save As or an Export button on a real window, and
  never Save a document that has no path. Leave no process behind when you finish.
- Commit on `seam` only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- A test or a demo script waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds` (`GATE_WAIT`, `demos/lib/gate.sh`), never on a clock of its
  own; a test `tests::clocks` fails when a test waits on a deadline in literal seconds.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- The changelog: one bullet under a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.2: the seam between the window and the geometry (2026-12-02)`, saying that
  nothing a person sees has changed. Leave `docs/` and `AGENTS.md` to the architect: say in
  your hand-back what `docs/ARCHITECTURE.md` should now say about the interface.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## Before you hand back

On a release build of your branch: `git merge main`, then build every target, tests
included (`cargo test --release --offline --no-run`); every `demos/*.sh` once (33 of them),
unchanged; `cargo test --release --offline --no-fail-fast`; the model's tests once more with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh` (it must read as recorded: you change no
geometry).

Timebox: about three hours.

## What to hand back

Your last message, and a copy in `report.md` in your report folder, at most 350 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then: how many places your list has, by kind (a) to (d); which you moved, each with
the question the window now asks and the type of the answer; what is left, in the order
you would take it; any place where the window's belief and the engine's truth differed;
the allowed list of the test that holds the seam; what `docs/ARCHITECTURE.md` should now
say; the files you share with the sketch's engineer; the totals.
