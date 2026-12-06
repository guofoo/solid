# stepback: does a STEP file this program writes read back as the body it was written from? (a diagnosis, read-only)

To an engineer who wrote none of the STEP writer or reader. You change no product file
and commit nothing: the architect decides from what you find. About an hour.

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 ; first
  `git checkout --detach main` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/stepback
  (make it). The report goes there as `stepback-report.md`, probes in `probes/`.
- Read first: /Users/edwardtan/git/solid-new/AGENTS.md ; finding 7 of
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-u-replay.md (its probes
  are under /private/tmp/claude-501/s/283008210176/scratchpad/reviewU/replay/ , `rf/`).

## Why

A reviewer, in passing, on `main`: the enclosure's STEP file, as this program exports
it, read back through `Document::from_step` gives 77,973.774 mm3 where the body it was
written from is 78,875.077: 901 mm3 low. Suspected, not traced; the reviewer thought
the reader. And a lever's export exits 1 with "tessellating face 10: 128 of 255
boundary edges did not survive triangulation". The changelog says: "Each solid an
export writes is first read back as an import would read it; one that would be refused
is left out." A file that reads back as a different part is worse than one refused.

## What to find out (each answer a table or a number, with how it was got)

1. **Reproduce the 901.** Which enclosure (the sample, the gate's part), exported how
   (the command line, as the demos do; never a window's button), read back how. Is
   77,973.774 the volume of an exact body built from the file, of a mesh, or of
   something else? What does the app itself show for that file imported (through the
   command line or a test's route; never the window's Import button), and with which
   mark (exact, "about")?
2. **Writer or reader.** Read the file with something that is neither: the face list
   and each face's surface and bounds against the body's own (count of faces, of
   edges, areas by face), and the closed-form volume of the part if it has one. Which
   face or faces account for the 901? Is the file right and the reader wrong, or the
   file wrong?
3. **Every part.** For every part of `tools/gate/parts`, `samples` and the five
   exchange samples of `demos/v0.27.sh`: export, read back, the body's volume beside
   the read-back volume, and the difference. How many differ by more than the body's
   own written digits, and through which kind of face or edge. Is there a test that
   claims this round trip, and what does it compare (does it compare volumes at all)?
4. **The export that exits 1** ("128 of 255 boundary edges did not survive
   triangulation"): is the tessellation needed to write a STEP file, or only for the
   check that reads it back? What a designer reads, and whether anything was written.
5. **What the changelog's sentence promises against what the code does**: where the
   read-back check is, what it refuses, and whether a wrong volume passes it.

## What to hand back

The report, then at most 250 words: is the 901 real, and whose (writer, reader, or the
reviewer's probe); the table of 3 in two lines; what a designer can meet today (an
exported file that another program reads as a different part? an import shown with a
wrong volume and no mark?); the smallest sound repair and where; every probe not run,
and why.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; experiments in
private copies under your scratch folder (`git archive` of your head, its own target).
`../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network requests, no
installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared by five
workers: one heavy run at a time. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> ./target/release/solid --remote <a COPY of a file, in your scratch folder> >
app.log 2>&1 &`, always with a file path, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone); never kill or pkill; never touch a `solid`
process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path: exports and imports
go by the command line or by a test, as the demo scripts do. A check that a body is
exact uses the display worker's final answer. Times from `date`. Honest reporting: a
probe not run is listed as not run.
