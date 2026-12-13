# `refsay1`, stage 1: the brief (a fresh Opus engineer), 2026-12-13

Decisions N-254, N-289, N-290, N-293. Stage 1 is the inventory and a proposal; the repairs
are ruled after it.

---

You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take the
first stage of a piece called `refsay1`, on a branch of that name that exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/audit   (branch `refsay1`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/refsay1/

**The rules that bind you are the file
/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md : read it whole before
anything else** (your worktree and your report folder are the two above; four threads:
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; the app only hidden, with private folders and a
file path, closed with `quit`; the binary has no `--help`; never Open, Save As, Import or
Export on a window; `patch` never typed bare; nothing under `vendor/`; commits on your
branch only).

## What the piece is about

A feature can stand on an edge of the part: a Fillet's pick, a sketch that projects an
edge, a Hole placed by two edge distances, a pattern's direction. When an earlier feature
is edited, that edge can get longer or shorter, split, merge again or go. The build finds
the edge again by one rule (`crates/engine/src/edge_match.rs`; decisions N-135, N-162,
N-180 in `docs/DECISIONS.md`), and where an end of the edge is no longer where it was
picked, the row, its panel and the status are supposed to say so (an "unheld end").

That is built and held by tables for two kinds of reference: a Fillet's or a Chamfer's
pick, and a sketch on a face. **For the other kinds nothing is said, and a number changes
in silence.** A reviewer's two parts (in the worktree under
`docs/notes/2026-12-12/review-al-5-evidence/parts/`, each under a `.solid.unchecked` name:
copy what you use into your report folder under `.solid`; the read is
`docs/notes/2026-12-12/review-al-refgone2-fifth-read.md`, items 1 and 2 and the two
paragraphs near its line 100):

- `driven-0`: a sketch on a free plane projects the part. Move Sketch 2's opening inward:
  Sketch 5's line goes from 65 mm to 100 mm and Part 3, an extrusion of it, from 11700 to
  18000 mm3, and nothing is said. The projection for a free plane
  (`prepare_plane_projection` in `crates/engine/src/bindings/sketch.rs`) never collects the
  unheld ends.
- `loft-start`: a Chamfer whose edge ends at a Loft follows it from 42.5 mm to 100 mm
  without a word; a Loft's side faces have no names.

`CHANGELOG.md` lists more of the same kind under v0.34.3 ("A Hole placed by two edge
distances, and a pattern's direction or axis taken from an edge, find their edges by the
same rule and say nothing when one ends elsewhere") and, under v0.34.4, what a designer
found by hand today ("Found by hand on this build, not repaired": the two items that name
`refsay1`).

## Stage 1: what is, in a table; then a proposal. No repair yet.

1. **The kinds of reference, from the code and not from this brief.** Every way a row can
   store a reference to an edge of a part: generate the list from the model's stored types
   and from the engine's resolving code (`crates/engine/src/bindings.rs`,
   `bindings/sketch.rs`, `edge_set.rs`, `part_reference/`), and say how you made it. For
   each kind: where it is stored, which function finds the edge again, whether it goes
   through the one rule, whether unheld ends are collected, and where they would have to
   travel to reach the row's notice.
2. **What each kind says today, on real documents.** For each kind, a real document (made
   with the model's commands, or the reviewer's parts) and each of these changes to the
   edge it stands on: longer or shorter at an end the reference was held at; split by a
   Cut; merged again; gone; an end face replaced by one without a name (the Loft). In each
   cell: what is built (a volume, or the length that moved, **against a figure worked by
   hand**) and what the row, the panel and the status say, word for word. Record it as a
   table of what IS (in the manner of `crates/model/tests/refgone.rs` and its
   `refgone/cells.txt`), marking each cell "said", "silent and the same number", or
   "silent and a number moved". The last kind is what the piece exists for: list those
   cells first in your report.
3. **Five wordings a designer met today, each with its cause** in one or two sentences and
   the line it comes from (the parts are in
   `docs/notes/2026-12-13/by-hand-15-parts/`; the notes in `by-hand-15-notes.md` beside
   them; `review-av-byhand15-probes.md` has the exact bar for the first):
   (a) a piece of an edge that is cut in two again (a Mirror of the Cut) is said to have
   "changed its ends", not to have split; (b) there a click on one piece adds it beside
   the lost pick ("2 edges, 1 lost") where after a split it takes the pick's place
   (decision N-275 is the law of a click); (c) both pieces of a split edge carry the same
   words in a receipt ("Extrude 1 edge (Line 2 / end)"); (d) an end face's notice says
   "copy 2 of Mirror 1" for a Mirror that makes one copy. (The same sentence said twice
   after Return is another engineer's: not yours.)
4. **One thing built now, because it is a test only:** the table of a click's promises
   (`app/src/edge_edit/tests/promises.rs`) does not hold its own counts. With its
   two-click setup taken out, 524 states are no longer made and its nine tests pass
   (review AL's tenth read, `docs/notes/2026-12-13/review-al-refgone2-tenth-read.md`). Pin
   the counts it prints (states, states made, made by two clicks, promises) so that a
   state that stops being made fails a test; show it fail with the setup out.
5. **The proposal, at most a page.** For each kind that is silent: where the unheld ends
   would be collected and how they reach the row; which sentences already said for a
   Fillet's pick or a face sketch would be said, unchanged, and which new ones are needed;
   what cannot be said because the kernel gives no name to stand on (name those cells:
   they stay listed); the order you would build in, smallest first; which files under
   `crates/engine`, `crates/model` and `app` it touches. Through the interface: no kernel
   type in `app`, nothing under `vendor/`.

Then stop and hand back. **Do not repair items 2 and 3 in this stage**: I rule the
proposal first.

## Runs (four threads; one heavy run at a time)

Your new table; `cargo test --release --offline -p solid-model --test refgone`; the app's
`edge_edit::` tests for item 4. If you touch nothing but tests, no whole crate is run in
this stage: say so. A window is started only where a sentence has to be read off the bar.

## Hand back

Commit on `refsay1`. Your final message is the report, at most 500 words: how the list of
kinds was made and the kinds; the cells where a number moved in silence, each with its
part, its hand figure and the figure built; the count of cells by mark; the five causes;
item 4 with what fails; the proposal in ten lines; the paths of the table and of anything
longer in the worktree; what you did not run; the head; the tree clean and nothing of
yours running.
