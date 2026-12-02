# v0.31 "Hole positions": a Hole at the points of a sketch (decision N-080)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, built in small versions that a person can use. Read
/Users/edwardtan/git/solid-new/AGENTS.md , docs/ARCHITECTURE.md , the entry for v0.31 in
docs/ROADMAP.md (its demo script is your target) and decisions N-050, N-057, N-062, N-063,
N-065, N-074, N-075 and N-080 in docs/DECISIONS.md before you start.

## Why

This morning a designer with ten years of SolidWorks built three parts on Solid. The first
thing they reached for and did not find, twice, and it stopped them both times: "a Hole
placed by a sketch point or a concentric relation". It is how the Hole Wizard works: pick a
face, put down points, dimension them, and every point is a hole. Today a Hole here is one
hole, placed by Centre, by X and Y in its face, or from two edges. Everything else that
designer asked for is built; this is the one that is left.

## What must be true (the rulings; they say what, not how)

1. **A Hole can take its positions from a sketch.** One hole at every free-standing point
   of the sketch. The ends of lines, the centres of circles and arcs, the corners of
   rectangles and anything on construction geometry are not positions. One feature, one row
   in the tree, whatever the number of points; the kinds (simple, counterbore, countersink,
   tapped), sizes and depths are those a Hole has today and are the same for all its holes.
2. **The Hole stores the sketch, not coordinates.** The holes are where the sketch's points
   are when the part is built. The sketch follows its face and its references to the part
   (N-057, N-063), so: edit a dimension and one hole moves; add a point and there is one
   more hole; resize the part and each hole is still where its dimensions to the part's
   edges put it; a point with a relation to the centre of a round edge of the part is a
   concentric hole and stays on that axis. The recipe belongs to the model and the engine
   evaluates it (as N-062 did for a cut): nothing a build produces is stored in the document.
3. **Where the sketch lies.** On a flat face of the part, or on a reference plane. The holes
   go square to it, into the part. On a plane that the part does not touch at a point, or
   where a point lies off the part, the feature fails and names the point ("Point 3 of
   Sketch 2 is not on the part"); it never makes the other holes and leaves one out
   silently, and a failed feature passes its body on (N-050).
4. **Each hole keeps its identity.** The faces and edges of a hole are named by its point,
   so a Measure, a dimension, a Fillet or a later sketch that refers to one hole stays on
   that hole when another point is added or deleted, and says so plainly when its own point
   is deleted.
5. **A sketch has a Point tool** if it has none today (find out: free-standing points may
   exist in the model without a tool). A point takes dimensions and relations like any other
   point of a sketch, including a snap to the part that keeps its relation.
6. **What is there stays.** The three placements of a single hole are unchanged. A Mirror or
   a pattern of a Hole that has several holes repeats all of them. Every older file opens to
   the same part. The change of file format takes file version 30 (read how
   `crates/model/src/file.rs` chooses versions).
7. No kernel type appears in `app`, `crates/viewport` or `crates/model`; the app asks the
   engine and the document, and does not look inside a name.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: a sketch with one point, with none ("Sketch 2 has no points"), with forty;
two points in the same place; a point on the edge of the face; a counterbore whose seat
breaks the edge of the part; the sketch on a plane above the part; the Hole while rolled
back; the sketch deleted while the Hole uses it; Undo and Redo through each.

## Two phases

`app/src/main.rs` is being split into modules by another engineer right now (decision
N-079). Until that lands, nobody else may change it, or the window's layout that lives in
it.

**Phase 1, now: the model and the engine.** The document's side (the placement, the Point
entity or tool's model side, the file format, undo), the engine's side (the evaluation,
names, failures), and their tests, with volumes against formulas you work out. You may add
or change files anywhere under `crates/`, and files under `app/src/` other than `main.rs`
only where the build requires it (an exhaustive `match`, a new field). Keep the app
building and every demo script passing. Hand back when phase 1 is done and checked (below),
with the interface the window will need.

**Phase 2, when I tell you the split has landed** (I will resume you with a message; you
keep your context): merge `main`, then the window: the Point tool, the Hole's panel ("At
the 4 points of Sketch 2"), the demo script `demos/v0.31.sh` in the style of the others, the
changelog entry for v0.31 at the top of `CHANGELOG.md` (what a person can now do, how, and
the known problems), and the few README lines the version makes untrue.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v015 , on branch `v031`, cut from
  `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/v031

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- Commit on `v031` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (the helpers are there: see `GATE_WAIT`), never on a clock of its own (AGENTS.md,
  "Checking the running app").
- Leave `docs/ROADMAP.md`, `docs/DECISIONS.md` and `AGENTS.md` to the architect: say in the
  hand-back what should change in them.
- Before each hand-back, on a release build of the branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`, and for phase 2 your own demo script
  five times in a row. Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about ninety minutes for phase 1. When time runs short, cut scope, stop at a
  clean commit and say what was cut. Do not run long to finish everything.

## What to hand back after phase 1

Your final message, at most 300 words, leading with "Phase 1 can be built on: Yes" or "No"
(and if No, exactly what stands in the way). Then: per ruling, what is true now and which
test shows it, with the volumes; the interface the window will use (the document's calls
and the engine's, by name, with one line each); what you found about points in a sketch
today; what you cut; the files you changed under `app/src/`, if any; the checks you ran and
their results.
