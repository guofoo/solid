You are an engineer who wrote none of this code. The architect has asked you for an audit of
the whole of Solid as it stands at tag `v0.14.5`: a SolidWorks-class 3D CAD application in
Rust on Makepad, about 53,000 lines in four crates plus a vendored B-rep kernel, built in
three days by agents in small versions. Read `AGENTS.md`, `docs/ARCHITECTURE.md` and
`docs/DECISIONS.md` first.

## Why

The owner has asked the architect to grade all the work after each batch of versions, with 90
of 100 as the pass (the points are in `AGENTS.md`, "The architect's grade"). Three reviews so
far looked for faults in behaviour. Nobody has yet looked at whether this code can be kept:
whether the next fifty versions can be built on it by engineers who meet it cold. Your audit
is the evidence for the 20 points "the code can be kept" and it will decide what is repaired
between this batch of versions and the next. Be hard on it. A finding without evidence is
worth nothing to the architect; a finding with a file and line, a command and its output is
worth a great deal.

## Rules for this audit

- Read-only as far as the product goes: change no tracked file and commit nothing. Probes
  (scripts, test files, malformed documents, logs) go in DIR, or as untracked files in this
  worktree that you remove before you finish.
- Five other engineers are building new versions in other worktrees. Do not read their work.
  Judge what is in your worktree.

## What to find out

1. **The seam.** `docs/ARCHITECTURE.md` says the UI reaches geometry only through `engine`
   and no kernel type appears in `app` or `crates/viewport`. Is that true? List every leak:
   a kernel or platform geometry type, a knowledge of how the engine names or numbers things,
   geometry worked out in `app` that belongs in `engine` or `model`.
2. **The UI thread.** Every place it can block for longer than a frame: reading or writing a
   file, solving, meshing, waiting on a worker, a lock or a channel, anything in the exact
   build. Measure where you can (the largest sample; a sketch of 200 lines; a pattern of 32).
3. **Threads.** The workers, cancelling, the swap from the preview to the exact body: a stale
   result applied, a race, state shared without care, a thread that never returns.
4. **Size and tangles.** `app/src/main.rs` is 4,185 lines and `crates/viewport/src/view.rs`
   1,966. What is in them? Where is the same state kept in two places, or the same logic
   written twice (parsing and formatting numbers, turning a name into words, failure
   messages, choosing which body a command acts on)? Which functions are longer than about
   150 lines? What split would cost the least pain, given that five branches are open against
   these files right now?
5. **Tests.** Which logic has none? Which tests pin something incidental and will break on a
   harmless change? Which are slow? What is the one ignored test?
6. **Panics.** `unwrap`, `expect`, indexing and arithmetic that a person or a file can reach.
   Try it: twenty malformed `.solid` files through `solid --export-stl`, absurd numbers in
   fields on the hidden window, a file of a newer version than this build knows.
7. **The file format.** How versions are read, what happens to a field this build does not
   know, whether anything a build produces has crept into the document.
8. **Cost.** Clean and incremental release build times, the binary's size, time from launch
   to the first frame, memory after opening each sample, the exact build times of
   `samples/flange.solid`, `bracket.solid` and `plate.solid` with `SOLID_ENGINE_TRACE=1`
   (926, 954 and 201 ms on an idle machine at this tag; the machine is busy today, so say
   what load you measured under).
9. **The vendored kernel.** How much of `vendor/` the engine reaches, what warnings it
   raises, how it is kept apart, and what would break when the owner next updates the
   platform (compare the revisions in `docs/ARCHITECTURE.md` with what
   `git -C ../mp/makepad rev-parse --short HEAD` and the same for `../mp/relax` say now;
   those two checkouts are read-only).
10. **The record against the build.** Take fifteen claims from `README.md` and
    `docs/ARCHITECTURE.md` and check each on the hidden window or in the code. List the ones
    that are no longer true.

## What to hand back

`DIR/audit.md`, and the same as your last message:

- First, the five things you would repair first, one line each.
- Then every finding, ranked by what it will cost a user or the next engineer, each with:
  the evidence (file and line, or the command and its output), the size of the repair (S:
  under an hour, M: half a day, L: more) and what could go wrong in repairing it.
- Then what is good and should be left alone.
- Then your own mark out of 20 for "the code can be kept", with the reasons, and what would
  bring it to 18.
- Say plainly what you did not look at.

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
- Builds are offline, and five other engineers are building on this machine at the same time:
  use `CARGO_BUILD_JOBS=4`. Your `target/` folder starts as a copy of the main checkout's, so
  the platform's crates are already built.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
