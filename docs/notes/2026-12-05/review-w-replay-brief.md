# Review W, the replay: `measure` after its second round

For reviewer W (the same reviewer who wrote review W). The engineer of `measure` has
answered your nine findings under a new rule, and says it can merge. You replay,
read-only as before: you fix nothing and commit nothing. **Your verdict decides more
than a merge this time** (decision N-110, below).

- What the engineer was told (the architect's six rulings from your report):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/measure-round2-brief.md
- Its hand-back, with the architect's reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/measure-handback-3.md
- Your own report, documents, references and logs:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/ (`review-w-measure.md`,
  `review-w-work/`), and your scratch folder.
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/v018 : first
  `git checkout --detach a3951c3a` there (the branch's head; the round is `0e9d34fb`,
  `3427e889` and `a3951c3a` after `096ab411`, plus a merge of `main`), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- A build of `main` to compare with: the frozen copy at
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (with `solid-remote`
  beside it). Build nothing and change nothing in the shared checkout.

## The rule the branch is now held to (decision N-110)

The engine's own measure may only **refine** the kernel's figure: a quantity (the
volume, the area, each coordinate of the centre, each face's area) is written from the
new measure only where the measure has checked itself by the divergence theorem and its
figure lies inside the interval the kernel's figure has on `main`; anywhere else the
window writes **exactly the characters `main` writes**. So no document may read worse on
the branch than on `main`. **If you find one document on which the branch writes a
digit wrong that `main` writes right, or writes fewer digits than `main`, the measure is
shelved as it stands** and the window keeps the kernel's figures. Say plainly, in your
first lines, whether you found one, and which.

## What to do, in this order

1. **The whole of your corpus on both windows.** Every one of your 208 documents (and
   the engineer's, and the 39 of `tools/gate/volumes.txt`), on the branch's build and on
   `main`'s frozen build, by the harness you built for `display.tsv`: the characters
   written for the volume, the mass, the area, the centre and a face's area, side by
   side, with your independent reference. Count: the same characters; more decimals on
   the branch and the reference inside; fewer decimals on the branch; a digit that
   differs, and which of the two holds the reference. The last two classes are named
   document by document.
2. **Your nine findings**, each by the document that showed it, one line each: "gone",
   "still there" or "changed to ...", with the characters on both windows. The drilled
   ball; the ball cut by a plane at z = 3 and at x = 3; the frustum whose radii differ
   by 1e-7 (its centre); the bores crossing 1e-5 off axis; the bored block a million
   millimetres from the origin; the three drills that gave a negative volume.
3. **The rule, by reading.** Is there one function that decides, for every quantity,
   between the measure's figure and the kernel's (find it; `crates/engine/src/digits.rs`
   was where the old rule lived)? Does the fallback give the kernel's value with the
   kernel's bound through the same formatter, with nothing of the failed measure left in
   it (no widened interval, no centre from the measure beside a volume from the
   kernel)? What do the routes of the hand-back's table mean: "Measure", "Kernel,
   measure checked", "Refused", "Triangles"? Of 452 rows the measure writes 73: say
   whether the 296 "Kernel, measure checked" are the measure agreeing and unused, and
   why it is unused.
4. **The checks, by reading and by running**: the sum of n dA and the three volumes
   (x n_x, y n_y, z n_z) within the bound claimed; a bound that is summed in absolute
   value leaf by leaf; the retained region of a face decided from the kernel's
   orientation or a known point, never from the sign of an area; an iteration at its
   limit making its edge unknown; every integral about the body's own middle. Then
   **put each back** in a private copy and count the rows that fail: the fallback
   widened round the new figure (the engineer: 15); closure off (5); the sign rule back
   (6); the origin as the frame (7); **the convergence checks off, which the engineer
   did not run against its own route list: run it** (it says 0 by figures and 6 rows
   by route). One that fails nothing is a finding.
5. **One step to the side of your corpus**, where a measure that checks itself might
   still pass and be wrong inside the kernel's interval: bodies the 452 rows do not
   hold. At least: a fillet and a chamfer on a drilled part; a shell; a torus cut by a
   plane and by a cylinder; a mirrored and a patterned body; a body placed far out on y
   and on z, and turned by an angle that is no multiple of 90; a very small body (a
   hundredth of a millimetre) and a very large one (ten metres); two bodies in one
   part. For each the characters on both windows and an independent reference. A
   closed form or a second integration is a reference; the other window is not.
6. **The six lines of `tools/gate/volumes.txt` that differ from `main`**: each against
   a figure of your own.
7. **Cost**: CPU of `tools/gate/volumes.sh` on the branch beside `main`'s, and the
   measure's share; that the UI thread never waits for it.
8. **The runs**: the engine's tests, the model's `measure_table`, the app's whole test
   crate, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo. Every
   expectation of text that the round changed: does any check less?

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for repairs taken out. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`. By hand the app
is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a file, in your
scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit` (confirm with
pgrep that it has gone); never kill or pkill; never touch a `solid` process you did not
start. The demo scripts and the tests start the app their own way, and that is allowed:
run `tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in nothing.
Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and never
Save a document with no path. A check that a body is exact uses the display worker's
final answer: the machine is busy. A part you save for the record that is not a Solid
document, or is refused on purpose, does not carry the name `.solid`. Times from
`date`. Wait for your own runs to end before you hand back. A probe not run is listed
as not run.

About an hour and a half.

## What to hand back

Your final message, at most 300 words. Its first line: **"Clean"** (no document reads
worse than on `main`; no wrong figure that `main` has right) or **"Shelve"** with the
document and both windows' characters, or what else holds the merge. Then: the counts
of step 1; the nine findings, a line each; the repairs put back and the rows that
failed; the step to the side; cost; the runs; the path of your report
(`review-w-replay.md` in your scratch folder), which lists every probe you did not run
and why.
