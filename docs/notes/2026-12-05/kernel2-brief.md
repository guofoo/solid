# kernel2: a fillet that ends where its edge runs tangent into the side of the part

To the kernel engineer of `kernel1`, for a new piece on a new branch. Decision N-111: the
second round of `kernel1` is accepted (read under N-085; its merge is staged on `main`
and the merged-tree check is running), fault 5 is closed at what you reached, and the
next kernel piece is this one, because a designer met it on an ordinary part. Decision
N-109 stands: a fault of the kernel is repaired in the kernel, not steered round in the
engine.

## The fault

The designer's lever (the ninth by-hand session): a web whose outline is two circles
joined by their outer tangents, extruded; a round boss on the large end, of the same
radius as that end, taller than the web; their union; an R3 fillet at the foot of the
boss. At boss radius 15 it builds. After a change of size (the large end and the boss to
radius 18) it fails, and no fillet of any radius from 1 to 4 can be made there again.

A reviewer cut it down and bisected it:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/kernel/boss-r18.solid
(Sketch 1: the web, centres 100 apart, R18 and R10; Extrude 1, Mid Plane 8; Sketch 2: a
circle of diameter 36 at the origin; Extrude 2, Mid Plane 16; Union 1, 35,942.868 mm3
against 35,942.8676 by hand; Fillet 1, R3, one pick on one half of the junction).
**Boss radius 17.09 builds; 17.125 fails**; so do 17.25, 17.375, 17.5 and 18 (a file for
each radius is beside it; they open on the branch `fillet2`, worktree
`.worktrees/audit`, and on `main` with the pick found by its stored point or not: build
your own cases by code, the files are for looking). The failure is in
`calculate_corner_edges`, `vendor/csg_brep/src/blend/fillet_executive/p3.rs`; the
facade's words for it are "cannot close a corner where the selected edges meet"
(`vendor/csg_brep_model/src/ops.rs:502`), said here with ONE edge picked. The Codex
engineer's diagnosis of the engine's side is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/fillet2-handback.md ; the review
is `review-u-fillet2.md` beside it (its section "The kernel's case").

What the shape is: the boss's wall and the web's end wall are one cylinder. The edge at
the foot of the boss is therefore open: an arc on the web's top face that ends, at each
side, at the point where the web's straight side wall leaves the cylinder, tangent to
it. At that end the web's top face narrows to nothing between the arc and the side
edge, so a rolling ball of any radius runs off the face before the edge ends. Why a
boss of radius 17.09 gets its end closed and one of 17.125 does not is the first thing
to find.

## What is asked

1. **The diagnosis first, in words a reader of the kernel can check**: what
   `calculate_corner_edges` is given at that end for 17.09 and for 17.125, what differs,
   and whether the 17.09 result is right or only passes (its volume against the
   reference of item 3). Half an hour of tracing is better spent than a guess. If the
   cause is a tolerance or a count that happens to flip there, say which.
2. **The repair in the kernel**, as commits that touch nothing but `vendor/csg_brep`
   and `vendor/csg_brep_model` (and their tests), each marked "Not upstream" where it
   stands, as in `kernel1`. The class is "a fillet along an open chain whose end vertex
   has the adjoining face's two boundary edges tangent to each other", not "radius 18".
3. **Held by a table generated from lists**, built by code in the facade's tests
   (`vendor/csg_brep_model/tests/`), every cell a body that builds or a named refusal
   the list expects, never "built or refused":
   - large end and boss radius: 12, 15, 16.5, 17.09, 17.125, 18, 20, 30;
   - small end radius: 5, 10, and equal to the large end (parallel sides);
   - centre distance: 60, 100, 200;
   - the step the boss stands above the web: 3 and 4; the fillet's radius: 1, 2, 3 and
     the step itself;
   - the junction on top and underneath; one half picked, and both.
   Each cell that builds asserts its volume against a reference worked independently
   in the test: the union's closed form plus the fillet's fill, the fill by a numerical
   integral of the rolling ball's section over the part of the arc where the ball's
   foot is on the web's top face (the reviewer's way: `hand/` and `probes/hand.py`,
   `hand3.py` in /private/tmp/claude-501/s/283008210176/scratchpad/reviewU/ ; write
   your own and compare with theirs on the designer's lever: 24,206.536788 with the
   fill 75.116894). Say what the tolerance is and why. **Boss radius 16.5 is a cell on
   purpose**: the reviewer's build and its hand figure are 0.0054 mm3 apart there and
   its two methods disagree by 0.0035; settle which is right.
   Each cell also asserts the kinds of the new faces (a fillet's surface, not a fitted
   one, where the kernel has one) and that the body is closed and valid by the kernel's
   own check.
4. **With the repair taken out the table fails**, as a count of cells, in the hand-back.
5. **One step to the side, reported and not necessarily repaired**: a boss flush with a
   straight side of a plate (the junction ends tangent to a straight edge); a square
   boss flush with two sides; the same lever with the fillet's radius larger than the
   step (it must be refused in words that say so). Each as a cell: builds to its
   figure, or is refused in words that are true; anything else is listed as a known
   problem with its test kept and ignored.
6. **The correction owed from the second round**, in a commit of its own:
   `vendor/csg_brep_model/tests/kernel_close_faces.rs` lists the cells it expects
   refused (none today) and fails on any other refusal.
7. **The facade's sentence** says what is true of what was picked: with one edge
   picked it does not say "where the selected edges meet". If the kernel can say which
   vertex or which two faces, the sentence names them in the facade's terms; the
   engine turns those into the names a designer sees, and that part is not yours.

## Evidence under N-085 (the architect reads every kernel commit in person)

As for `kernel1`: the kernel's own tests before and after (the same names pass); the
facade's tests; `tools/gate/volumes.sh` before and after, the 39 bodies with their
faces and edges; the engine's, the model's and the app's tests and every demo once at
the end. A line of the volumes table that changes is shown old and new with the reason
and the independent figure it moved toward. Logs under your scratch folder as
`kernel2/`.

## Where

- Worktree /Users/edwardtan/git/solid-new/.worktrees/v016 , on a new branch `kernel2`
  cut from `kernel1`'s head `072e72d9` (it is already made and checked out for you if
  `git branch --show-current` says `kernel2`; if not, make it). `main` takes `kernel1`
  when the merged-tree check passes; `git merge main` before the hand-back.
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/kernel2 (your `kt.sh` and
  the scratch workspace of `kernel1/` still point at this worktree's `vendor/`).
- The branch `fillet2` (not merged; a Codex engineer) changes `crates/engine/src/exact/`
  and the model's tests of the lever, and says the kernel's refusal in the window. You
  change nothing under `crates/` or `app/`. When your repair lands, its tests that
  expect radius 18 to fail will be turned by whoever merges second: list in the
  hand-back what an engine test should now expect (which radii build).

## Rules that are not negotiable

All of `kernel1`'s: `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs, no external crates; offline builds with
`CARGO_BUILD_JOBS=6`; the machine is shared by five workers; by hand the app is
started only hidden, with a file path and private data and lock folders, and stopped
with the remote client's `quit` (never kill or pkill, never a `solid` process you did
not start); the demo scripts and the tests start it their own way. A test waits for a
fact, never on the clock. Honest reporting: a failure is a failure, a skipped check is
skipped. Changelog: a piece under `## v0.34.1: repairs only`, before its one list of
known problems.

About four hours. At two hours, if the cause is not found, hand back "No" with the
trace so far and what you would try next: do not widen a tolerance to get the lever
through.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; the cause, in three sentences; the repair, where; the table's cells, how many
build, how many are refused and in which words, how many fail with the repair out; the
designer's lever and the smallest case with their figures; radius 16.5 settled; the
step to the side; the kernel's tests, the facade's, the volumes table (any line that
moved, old and new), the suites and the demos with counts; what an engine test should
now expect; what is left. Hand back as you did before; if that way is closed to you,
send the same text with SendMessage to "main".
