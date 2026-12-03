You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. You are in a git worktree of the project, on a branch of your own, `uithread`,
cut from today's `main`. Read `AGENTS.md` and `docs/ARCHITECTURE.md` first, and decisions
N-078 and N-079 in `docs/DECISIONS.md`.

## Why

Rule 4 of this project: **the UI thread never blocks. Modeling runs on a worker.** An audit
and five reviews have each found a place where the window's own thread still does work
whose cost grows with the size of the part. On the small samples none of them can be felt,
which is why they are still there. A designer's real part is not a sample: an enclosure's
preview today has 532,000 triangles, and an imported STEP file can be megabytes. The
architect's grade gives 20 of 100 points for "the code can be kept: the seam holds, the UI
thread does not block", and this is where it loses them. The places are yours.

The evidence, each with file and line as it stood when it was written (the files have moved
since: `app/src/main.rs` was split into modules, decision N-079):
- `docs/notes/2026-12-02/audit-v0.14.5.md`, finding 6, the table "UI path".
- `docs/notes/2026-12-02/review-a-document-first-eight.md` ("Adding a primitive does
  geometry work on the UI thread").
- `docs/notes/2026-12-02/review-b-geometry-first-eight.md` ("Sketch dimension solving still
  runs on the UI thread").
- `docs/notes/2026-12-02/review-d-geometry-second-eight.md` ("Save serializes and escapes
  every embedded STEP string on the window thread").
- `docs/notes/2026-12-02/review-f-afternoon-of-v0.31.md` ("UI thread", under "Split, merges
  and architecture").

## What must be true (the rulings; they say what, not how)

1. **Measure first, and report the numbers.** Make three large documents as fixtures or by
   script (say how): a part whose display mesh has more than 500,000 triangles (a Shell of
   a tapered body does it; `tools/gate/parts/enclosure.solid` is a start); a document with
   an embedded STEP part of several megabytes (`solid part.step` imports; the tests of STEP
   import have files and a writer); a sketch of 500 curves with dimensions. For each of the
   paths below, the CPU time on the UI thread of one event, and the count of what it
   visited (triangles, edges, bytes, curves): a pointer move over the part; a click that
   picks a face, an edge, a hidden edge in Wireframe, Select Other; Section switched on and
   its plane turned and dragged; Save; adding a primitive beside the part; a dimension's
   value committed in the large sketch; Sketch on Face with its snap points; the first
   display of the part after Open. In CPU time and counts, never against the clock
   (decision N-078).
2. **Nothing on the UI thread costs more than a frame.** Any of those paths that takes more
   than 8 ms of CPU on the UI thread for the large documents is repaired, the worst first:
   the work moves to a worker (the engine's, the file's, or one of the view's own) and the
   window shows what it has until the answer comes, or the work gets an index so that it
   no longer visits everything (a grid or a tree over triangles and edges for picking,
   built off the UI thread when a mesh arrives). What is shown, picked or saved is the
   same generation of the document throughout: a pick is never answered from a mesh older
   than the one drawn, a section cap never from another orientation, and Save writes
   exactly the revision that was current when it was asked for.
3. **Save does not serialise on the UI thread.** The document is handed to the file worker
   as a snapshot, and its text, embedded STEP included, is made there. Everything the last
   two days established about Save stays true and stays tested: a Quit or a close during a
   Save is held until the write is confirmed; the recovery copy; the notice for a file open
   elsewhere; what a held Quit says (`app/src/file_commands.rs`, `working_files.rs`).
4. **A test holds each repair by a count**, so that it cannot come back: "a pointer move
   over a mesh of N triangles visits at most this many", "Save calls the serialiser on the
   file worker's thread". And one test that fails if a function marked as UI-thread-only
   reaches one of the known heavy functions, if that can be had cheaply; if not, say what
   would be needed.
5. Sketch solving on the UI thread is a known and deliberate state. Measure it (ruling 1)
   and report; move it only if the 500-curve sketch costs more than a frame per committed
   value, and then say how a person sees the sketch while it solves.
6. Nothing a person sees changes except that the window stays quick: the same picks, the
   same words, the same files. Every demo script passes unchanged; if one must change, the
   change is the smallest, in the same commit, with its reason.

For every path you repair, name its neighbours and test them too.

## Where others are

Three engineers are at work in other worktrees. One makes sketch commands work command
first and gives patterns a second direction (`app/src/sketch_tools*`, `sketch_copies*`,
`patterns.rs`, `features.rs`, `commands.rs`). One merges holes on round faces
(`app/src/finish/`, the engine's hole code, `crates/model/src/file.rs`). One merges a trust
check on mesh cuts (`crates/engine/src/mesh_engine.rs`, `mesh_boolean.rs`). The viewport
crate, `app/src/sections.rs`, the save path and picking are yours alone. Where you must
change a file one of the others lives in, make the smallest change and name it. **Change
nothing under `vendor/`.**

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in your report folder:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread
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
- Commit on `uithread` only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- A test or a demo script waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds` (`GATE_WAIT`, `demos/lib/gate.sh`), never on a clock of its
  own; a test `tests::clocks` fails when a test waits on a deadline in literal seconds.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- The changelog: bullets under the heading
  `## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)`
  at the top of `CHANGELOG.md`, written for a person who uses the app. Leave `docs/` and
  `AGENTS.md` to the architect.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## Before you hand back

On a release build of your branch: every `demos/*.sh` once (31 of them);
`cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh` (it must read as
recorded: you change no geometry); and on the hidden window, with the large part open: a
grabbed frame of Section on, of a picked hidden edge, and of the part after Save, quit and
reopen.

Timebox: about three hours. Order: the measurement, then the repairs worst first. When time
runs short, stop at a clean commit and say exactly what is done, with the table of numbers
before and after, and what is still over a frame.

## What to hand back

Your last message, and a copy in `report.md` in your report folder, at most 350 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then: the table of paths, with CPU time and counts on the UI thread before and
after, for the three large documents; what moved to which worker and what got an index;
how the generation is kept the same for a pick, a cap and a Save; the tests that hold each
by a count; what is still over a frame and why; the files you share with others; the demo
scripts you changed.
