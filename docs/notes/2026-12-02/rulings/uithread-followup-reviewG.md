Your work on the UI thread was read and run by a reviewer who did not write it, before I
merge it. Most of it held, and held well: the indexed pick gave the same face, edge and
Select Other order as a plain scan at 50,964 pointer positions over eight meshes and twelve
view set-ups, with no difference; three quick turns of the section plane drew and picked
only the last orientation's cap; the Save snapshot was byte for byte the live document's for
53 files; 672 dimension edits on the worker matched the in-place edit, Undo included. Thank
you: that is careful work, done fast.

The review's verdict is "merge after two repairs", and both are in the new dimension worker.
The review: docs/notes/2026-12-02/review-g-ui-thread.md (read all of it); its probes:
docs/notes/2026-12-02/review-g-probes/ . A probe is where your failing test starts, and it
stays as a test. First `git merge main` on `uithread` (see below what landed).

## What must be true

1. **Nothing a person does while a dimension is being solved is lost, and nothing is done
   out of order (findings 1 and 2).** Today: a second typed value, a click in the view or
   the tree, or a panel button during a solve is dropped without a word (typed 3.5 after
   2.5: the document, the field and the status all show 2.5); and a sketch key (Delete,
   Backspace, Return) is not held at all: it changes the document at once, the solve's
   answer is then thrown away, and everything queued behind it goes with it, so that a
   Save pressed after it never starts, the file lacks the earlier edit, and nothing says so
   (`app/src/dimension_edit.rs:183-186` and `:199-206`; the way in is `app/src/main.rs:276`,
   KeyDown to `sketch_key`). On `main` the UI thread was blocked, so everything a person did
   was applied in order after the solve. That order is the contract, and the worker must
   keep it:
   - Every input that changes the document, or whose meaning depends on the document
     (a typed value, a key in the sketch, a click that picks, a tree row, a panel button,
     a command, Undo, Redo, Finish Sketch, Save, Close, Quit), that arrives while a solve
     is out is **held in the order it arrived and applied in that order when the answer
     has been applied**. One queue, one gate, and every way in goes through it: list the
     ways in (events, actions, commands, replies, the remote client) and show that each
     does.
   - Input that only moves the view (orbit, pan, zoom, hover) is not held.
   - When a solve fails, or its worker is gone, what was held is still applied in order,
     against the document as it then is; each thing that can no longer be done says so in
     words; a Save or a Quit that was held is never dropped.
   - If one of these cannot be held (say which and why), it is refused at once in words
     that say the sketch is still being solved. Never silence.
2. **Escape during a solve**: highlights it cleared do not come back with the answer
   (suspected S1). Settle it with a test.
3. **Sketch points on a Hole** is not dropped silently when the selection or the revision
   changes under it, and "Finding the sketch face" does not stay on screen (suspected S2).
4. **A body is never missing from the view while its mesh is packed** (suspected S3): a
   large mesh that reaches `set_scene` directly (a failed feature's preview, the history
   row's fall-back) is drawn from what there was until the packed one is ready, and Fit
   frames it.
5. **The timing trace** for a dimension works again (finding 3: `PENDING` in
   `app/src/sketch_timing.rs:10-16` is thread-local, set on the worker and read on the UI
   thread).
6. **Selecting a large sketch does not freeze the window.** The reviewer selected a sketch
   of 2,000 curves and the UI thread was held for 35 seconds (a remote `quit` waited that
   long); 1,000 curves froze it too. It is older than your branch, and your own report
   says 25 to 640 ms at 500 curves "for drawing and constraint inspection". Measure it at
   500, 1,000 and 2,000 curves in counts (what is visited how many times per selection),
   find what grows faster than the sketch does, and repair that; say what is left. The
   changelog says what is true.

For every case you make work, name its neighbours and test them too: two values typed in a
row on the same dimension and on two; a value, then Undo, then a value; a value, then
Finish Sketch, then Save, then Quit, all before the first answer; the same with the worker
made slow by a test hook (a count or a gate it waits on, never a sleep), and with the
worker gone.

## What landed on `main` since you branched

v0.32 "Holes where a designer puts them" (a Hole from a point on a plane drills to the
part; a Hole's Depth is a list; From two edges takes any straight edge; file version 32;
`app/src/finish/`, `hole_points.rs` among them, which you also changed: resolve with both
sides' intent, their repair there takes the face from the hole's placement instead of a
search of the display triangles); the truth repairs (a clicked dimension stores its value
rounded to 0.000001 mm through `fields::without_noise`, the Value field shows the stored
value in full: `app/src/dimensions.rs`, `fields.rs`); small true-ups (names of copies in
the status, a second press of a feature button while it builds). After the merge build
every target, tests included: `cargo test --release --offline --no-run`; two branches
that merged cleanly as text did not compile together today.

No test of either side is deleted, weakened or ignored. If two cannot both be true, stop
and tell me which.

## The rules, as in your brief (read them again)

Edit files only in this worktree and in your report folder. No network, no installs, no
external crates; builds offline with `CARGO_BUILD_JOBS=6`. The app only with its window
hidden and folders of your own; stopped with the remote client's `quit`, never kill or
pkill; never Open, Import STEP, Save As or an Export button; never Save a document with no
path. Commit on `uithread` only; never `main`; never push; never rewrite history. A test
waits for a fact, never on a clock of its own. Change nothing under `vendor/`. The
changelog: your bullets under a new heading at the very top of `CHANGELOG.md`,
`## v0.32.1: the window stays quick on large parts (2026-12-02)`. Leave `docs/` and
`AGENTS.md` to the architect.

Before you hand back, on a release build of the merged branch: every `demos/*.sh` once (32
of them now); `cargo test --release --offline --no-fail-fast`; the model's tests once more
with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`. Timebox: about two hours. Order: 1,
then 6, then 2 to 5.

## What to hand back

Your last message, and a copy in `report-reviewG.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: the queue and its gate, and the list of ways in with how each goes through
it; what is held and what only moves the view; what happens to held input when a solve
fails; the counts for selecting a sketch of 500, 1,000 and 2,000 curves before and after;
the suspected three, each settled; the totals.
