# mirrorframe1, stage 1: a sketch on a mirrored copy that moves with no word; a measurement, cause first, no source changed (brief to a fresh Codex engineer), 2026-12-19 (decision N-504)

You are an engineer on a Rust CAD application (`solid`, on Makepad). Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/frameM`,
  branch `mirrorframe1`, cut from `main` today.
- Your folder (probes, tables, logs, parts, the report):
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/`.

This stage changes no source and commits nothing. `git status --short`
is empty when you hand back. Probes are test files or examples you add
and take out again; their copies stay in your folder.

## The fault as it was found

Another engineer, measuring something else, found it on the way
(`docs/notes/2026-12-19/repeattoggle1-stage1-report-agy.md`, sections 3
and 4; its tables `toggle_made_after.tsv` and `toggle_keep_off.tsv` in
`docs/notes/2026-12-19/repeattoggle1-stage1-evidence/`). A Mirror; a
later row made on the mirrored copy, whose saved pick carries the
Mirror's `instance 1` and is rewritten by nothing; then Keep original is
ticked or unticked:

- a Hole on the copy's face fails: "The hole entry is outside its named
  face." A failed row with a sentence.
- **a sketch on the copy's face, with its Extrude, builds to the right
  volume somewhere else.** A wrong part with no word.

That engineer's reading, which I have not verified: the engine keeps one
frame per item (`item_frames`, `crates/engine/src/lib.rs`; read in
`crates/engine/src/bindings.rs`, `face_plane.rs` and
`hole_placement.rs`), and the mirrored item's frame is the reflected one
while only the copy exists and the original's when both do. It was
measured on a branch that is not in `main`; `bindings.rs` is the same
file there and here. Take the reading as a claim.

## What I ask

1. **Reproduce it on `main`'s code**, in the model and once by hand in a
   hidden private window, as a person would: a plate with a boss, a
   Mirror of the boss with Keep original on, a sketch on the mirrored
   boss's top face, an Extrude of it; then untick Keep original. Where
   is the Extrude, by your own measure, and what does the window say?
   Tick it again. Save, reopen. A frame at each step.

2. **`frame_cells.tsv`.** Stocks (a boss, a pocket, a hole, a rib, the
   whole body), by feature and by whole body, the mirror plane apart
   from the stock and cutting through it; the later row on the copy (a
   sketch with an Extrude, a sketch with a Cut, a Hole on the face, a
   Hole at sketch points, an Extrude Up to Face, a reference Plane with
   a sketch on it, a Fillet, a Chamfer, a Shell that opens the face);
   made while Keep original was on, and while it was off; then the box
   changed once, and there and back. For each cell: built before and
   after; the volume against a hand figure; **the place** of the row's
   own geometry by your own measure (a section, or the centroid of what
   the row added or removed) against where it was made; the sentence if
   it failed. Three counts: right; failed with a sentence; **in a wrong
   place without a word**.

3. **How wide the class is.** The same later rows on a copy of a Linear
   and of a Circular Pattern (instance 1 and 2), then: the count, the
   spacing or the axis changed; Whole body changed; the repeat switched
   off and on; the repeat removed alone. A Mirror whose plane or offset
   is moved; a Mirror of a Mirror. Any state in which a row made on a
   copy builds elsewhere than on its copy without a word. And every
   reader of the frame (the three files above, each place): which
   command goes through it, and which cells of your table cover it.

4. **The cause, shown.** For one cell that lands wrong: a probe that
   prints the frame the row was made with and the frame it is rebuilt
   with at each step (made, unticked, ticked), and where each comes
   from. Not a reading alone. Say whether one frame per item is wrong in
   principle for an item that has several instances, or right with one
   wrong entry.

5. **Files.** Of the tracked parts, how many hold a row whose pick is on
   a copy (`instance k`, k ≥ 1), by kind of row and kind of repeat, and
   whether any holds a Mirror with Keep original off. Counts only;
   nothing is built differently. And a part saved in the moved state:
   what the file holds (is the wrong place in the file, or only in the
   build), and what `main` shows when it is opened.

6. **What you would repair**, the narrowest, with every row of your
   table it would change and what it would leave alone. Then stop: the
   repair is ruled from your tables.

## Rules

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo
command; release, offline; one heavy run at a time. No wait on a file or
a process without a bound and an end you can reach. The app is started
only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder) and ended with
the remote client's `quit`; never `kill` or `pkill` in any form, signal
0 included. The `solid` binary has no `--help`: `solid --help`, `solid`
alone or an unknown flag opens a real window on the owner's screen.
Never Open, Import STEP, Save As, Export STL or Export STEP on a window,
and never Save a document without a path. `patch` in this shell is an
alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. A part you keep is named `.solid.unchecked`. Nothing
under `vendor/` is touched. Times from `date`.

If a build does not start in the worktree, stop and say what it printed.

## Hand back

`report.md` in your folder and the same as your last message. First
line: how many cells land in a wrong place without a word on `main`,
and the shortest way a person gets there. Then: the replay with its
frames; the table's three counts by stock, row and change; how wide the
class is; the cause with the probe's output; the files; what you would
repair and what it would change; what you did not run; `git status
--short`.
