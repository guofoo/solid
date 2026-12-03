# Review G: the UI thread's work moved to workers, read and run by someone who did not write it

You are reviewing one branch of "Solid", a SolidWorks-class 3D CAD application in Rust on
the Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (rule 4 and
"Checking the running app"), and decisions N-078 and N-086 in docs/DECISIONS.md.

## What it is

Rule 4 of the project: the UI thread never blocks. An audit and five reviews had each found
a place where the window's own thread did work that grows with the part. One engineer has
now moved them, in about forty minutes, in one commit of 1,362 lines over 29 files (branch
`uithread`, commits `f782f236` and `5cf2c5ed`):

- **Picking** uses an index over the drawn mesh (`crates/viewport/src/view/picking.rs`, new;
  `view/parts.rs`, `view/parts/edges.rs`): a pointer move over 540,000 triangles went from
  15 ms and 540,288 triangles visited to 0.15 ms and 143.
- **Section caps and highlights** are built on the viewport's worker
  (`view/section.rs`, `view/section/worker.rs`, `view/replacement.rs`).
- **The first display of a part** packs its mesh on a worker.
- **Save** serialises the document on the file worker from a captured revision
  (`app/src/file_commands.rs`, `disk/recovery.rs`, `crates/model/src/document.rs`).
- **A dimension's value committed in a sketch is solved on a worker** (`app/src/dimension_edit.rs`,
  new, 331 lines; `sketch_ui.rs`, `replies.rs`, `actions.rs`): 1,380 ms on the UI thread for
  a sketch of 500 curves became 2.3 ms; "the old sketch stays visible until the dimension
  worker returns".
- **Sketch points on a Hole** resolves its support off the UI thread (`app/src/finish/hole_points.rs`).

Its engineer's report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/reports/uithread-report.md .
All 31 demo scripts pass unchanged and 1,678 tests pass. That is exactly the state in which
six earlier reviews found seventy faults. Moving work to another thread is where a program
starts to show one thing and hold another: a pick answered from an older mesh, a cap from
another orientation, a Save of a revision that is not the one on screen, an edit applied
after the next one. I want that look from you before this is merged, the worst first, and
above all **what happens when a second thing is asked for before the first has answered**.

Form your own view from the code, not from its comments, tests or report. **Break it by
running it**: a review that only reads is half a review. Probes I want run at least (add
your own), each as a throw-away test or on the hidden window:

- **Picking against the old way.** A differential test: for several meshes (a box, a part
  with holes and fillets, `tools/gate/parts/enclosure.solid`, the engineer's large fixture
  if you can make it: the report says how) and a few thousand pointer positions each,
  including on silhouettes, on edges, at shared vertices, over empty space, with Section on,
  in Wireframe, with a hidden body, with a body moved by its handles: the indexed pick
  gives the same face, edge and order for Select Other as a plain scan over every triangle
  that you write yourself. Any difference is a finding.
- **Staleness.** Change the part (edit a dimension, Undo, Roll Back, hide a body, open
  another file) and pick at once, before the new mesh has been indexed: is the answer from
  the mesh that is drawn, from the old one, or refused? Turn the section plane quickly
  through three orientations: is a cap of an earlier orientation ever drawn or picked?
- **Dimensions on a worker.** Commit a value and, before it returns: commit a second value
  on another dimension; on the same one; press Undo; press Escape; press Finish Sketch;
  delete the dimension; delete the curve; draw a line; Save; Quit. A value that cannot be
  solved (over-defined, a negative length, zero). A typed value that makes the feature
  after the sketch fail. What does a person see while it solves, and is what they see ever
  not what the document holds? Is the order of two edits ever swapped? Does one Undo still
  undo one edit? Does the sketch solver comparison (`SOLID_SKETCH_COMPARE=1`) still run on
  the path a person uses?
- **Save on a worker.** Edit, Save, and edit again before the write is confirmed: which
  revision is on disk, is the window marked modified, does a second Save write the newer
  one? Save then Quit at once; Save then close; Save of a document with an embedded STEP
  part while a build is running; Save while the file is open in another copy; the recovery
  copy written during a Save. The words a held Quit shows (they were repaired this
  afternoon: `app/src/file_commands.rs`, `working_files.rs`) are still true.
- **First display and highlights.** Open a file and click before the mesh is packed; select
  a row in the tree before it is; Fit; a failed feature's preview.
- **Threads.** A worker that panics or is dropped: does the window say so, or wait for
  ever? Every new wait in product code ends on a fact (decision N-078). Nothing is joined
  on the UI thread while a person waits.

## Where things are

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017 , on branch `uithread`, with
  everything committed. `git diff main...uithread` is what to review, with the code it
  leans on. Work only there.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG
- The engineer's fixtures, logs and frames (you may read them):
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread
- The platform is Makepad at ../mp/makepad (read-only; never edit it).

## Rules that are not negotiable

- This is a read-only review of the product code. Change no file under `crates/*/src`,
  `app/src`, `vendor`, `demos`, `tools` or `docs`, and commit nothing. You may add
  throw-away test files to prove a finding (keep a copy of each under `probes/` in your
  scratch folder, say where it is, and remove it from the worktree before you finish, so
  that `git status` is clean).
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- To prove a finding on the real app, start it only with its window hidden and private
  folders: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`), drive it as the demo scripts do, and stop it with
  `./target/release/solid-remote N quit`. Confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path: each raises a native panel on the owner's screen.
- The main checkout and every other folder under /Users/edwardtan/git/solid-new/.worktrees/
  belong to others: never write there.
- Say how long you worked only from the clock (`date` at the start and at the end).

## What I want back

Write the review to `review-g.md` in your scratch folder as you go, with:
1. **A verdict in its first line: merge as it is; merge after these repairs (list them); or
   do not merge, and why.**
2. Findings, most severe first. For each: file and line, what is wrong, and a concrete
   scenario (what the user does, what happens instead of what should). Mark each CONFIRMED
   (you showed it with a test or on the window, or can show it from the code beyond doubt)
   or SUSPECTED (say what would confirm it). Severity: data loss or corruption, crash or
   hang, wrong geometry or wrong numbers shown, wrong behaviour, cosmetic.
3. For every probe you ran, its result in one line; a probe that passed is a result.
4. At most six tests that should stay in the repository.

It is fine to say "I found nothing wrong in X". Do not pad the list, and do not report style.

Your final message is a digest in at most 350 words: the verdict, how many findings by
severity, each confirmed finding in one line with its file, the suspected ones in one line
each, which probes passed, the two clock times, and the path of `review-g.md`.
