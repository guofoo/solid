`sketch6` is on `main` as v0.33.10 (merge `e8fa4e6c`, file version 41). A reviewer who
wrote none of it then ran it for an hour against the build before it: 2,384 edits of
fully fixed sketches gave the same points to 9e-7 and the same refusals, the CPU per typed
dimension is unchanged, cycles of references are refused in words, files of versions 36
to 41 save to the same bytes. That is a strong result for a solver change. It also found
that the thing the change was made for still happens for some typed values, and two
smaller things. They are yours. You are in the same worktree on a new branch, `sketch7`,
cut from today's `main`.

The review: docs/notes/2026-12-03/review-j-solver-names-hole.md (findings 1 and 7b, and
the second item of "Found on the way"). Its throw-away tests:
docs/notes/2026-12-03/review-j-probes/ (`zz_review_j_axis.rs`: `review_j_axis_scan`,
`review_j_axis_scan_fresh`, `review_j_axis_polish`; `review_j_counterbore_and_mirror_points`).
A probe is where your failing test starts.

## What must be true

1. **The centreline stays for every typed value that the sketch can take (finding 1).**
   On `docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid` (the designer's shaft, the
   file your change was made for), 14 of 387 typed diameters still move the centreline:
   22.6 to 23.9; at 23 the part is a tube, 16,548.339 mm3 where the solid is 16,619.025.
   On `axis-drift.solid`, 28 of 401: 26.1 to 27.4 and 32.6 to 33.9; a diameter of 33
   reads 30,057.188 mm3 on the window where 31,070.351 is right, and nothing is said
   because that Revolve already had a bore. A fresh sketch does the same: a change of the
   radius by 1.3 to 1.95 mm, up or down, drops the hold, whatever the sketch.
   - **Find the cause first** and say it in two sentences. The reviewer's reading, marked
     as suspected: the held trial converges loosely, the check that follows it
     (`solve(&inspect)` with no iterations) rejects the pose, and the edit drops to the
     free solve; holding the centreline's ends by permanent Fix rows solves at once; the
     ordinary solve started from the held pose keeps the centreline (it moves 5e-9).
   - Then: for every value of the scan, on all three sketches, the centreline's ends stay
     to 1e-7 and the profile takes the change. The reviewer's scan stays as a test, with
     a finer step across the old bands and at their edges.
   - **A held solve that fails is never followed silently by one that moves what was
     held.** If the sketch can only take the value by moving the reference or a
     centreline, it does so, and the status says which thing moved and by how much, once,
     in words a designer can act on ("Line 1, a centreline, moved 0.75 mm to make room
     for Diameter 1. Fix it to hold it."). The notice on a Revolve whose bore **changes
     size** by such a move is given as it is for a bore that appears.
2. **A dragged or moved point leaves a mirror line where it is (finding 7b).** A vertical
   centreline from (0, -30) to (0, 30), not fixed; the point (12, 3) mirrored about it
   with Sketch Mirror; the original moved to (15, 4), by a drag or by its X and Y in
   Properties (`sketch_move_point`): the copy goes to (-14.035, 2.540) and the centreline
   turns. The copy goes to (-15, 4) and the line does not move: a drag and a typed move
   hold construction geometry and what a Mirror, a Ring or a Row is made about, as a
   dimension edit now does, and let go only when nothing else can move. Dragging the
   mirror line itself still moves it, and the copies follow.
3. **An edit and its opposite both go through ("Found on the way").**
   `docs/notes/2026-12-02/by-hand-5/channel.solid`, Sketch 3: change the dimension of 12
   by +5 percent, then type its old value back: refused, "exceeds the absolute tolerance
   ... Conflicts with Distance Point 6 to Vertical axis = 12 mm" (the build before yours
   does the same). A dimension set back to a value the sketch held a moment ago is
   accepted. Find why it is not; this is the sketch whose fixed guide you met in
   `sketch5`.
4. A fully fixed sketch solves exactly as before: the reviewer's differential (every
   driving dimension of every tracked file's fully fixed sketches by +10 and -10 percent)
   is the bar; keep a form of it as a test against values recorded from today's `main`.
   The solver comparison and the round trip of every file stay as they are.

The neighbours, each tested: two diameters to one centreline, each stepped through the
old bands; the centreline at a slant and off the origin; a radius distance in place of a
diameter; a profile fully tied (nothing else moves); a drag of a point tied to the
centreline; a Ring's centre and a Row's direction line under a drag of a copy; Undo and
Redo across a move that had to say something.

## Not yours

The same review found things in the digits the window writes (a stored sketch within the
document's tolerance, the bound of an exact volume): another engineer has them, in
`crates/engine/src/digits.rs`. And in the Hole on a round face and Replace Reference:
others. Leave those.

## Where others are

Review H's repairs (`app/src/commands/picking.rs`, `app/src/patterns/`, the guard tests);
Delete with what is built on it and a Fillet's edges; Revolve Cut; the digits
(`crates/engine/src/digits.rs`, `app/src/mass_properties.rs`); Replace Reference
(`crates/model/src/document/attachment.rs`, `crates/engine/src/bindings.rs`). A second
reviewer is reading other work, read-only. Where you must change a file one of them
lives in, make the smallest change and name it. Change nothing under `vendor/`.

## The rules, as before (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `sketch7` only; never `main`; never push; never
rewrite history. A test waits for a fact (the hang limit is 900 s) and takes its
temporary folder from `TempPlace`. Demo scripts: the smallest change in the same commit,
listed with its reason; a script still checks what it checked. The changelog: a new
heading directly under the entry of v0.34 at the top of `CHANGELOG.md`,
`## v0.33.11: the centreline stays for every value (2026-12-03)`, and take the three
lines about the centreline and the mirror line out of v0.33.10's known problems when they
are no longer true. Leave `docs/` and `AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included; `demos/v0.22.sh`, `demos/v0.25.sh`, `demos/v0.30.sh` and `demos/v0.33.sh` three
times each; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`;
the model's tests with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on the
hidden window, with frames you look at: `axis-drift.solid` with the diameter typed as 33
(31,070.351) and as 26.5, and the mirrored point moved. Timebox: about two hours. Order:
1, 2, 3. When time runs short, stop at a clean commit and say what is done.

## What to hand back

Your last message, and a copy in `report-sketch7.md` in your report folder, at most 250
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: the cause in two sentences; how many values of each scan now hold, of
how many; the words when something held had to move; the mirrored point; the cause of
the refused return to 12; that fully fixed sketches solve as before, by which test; what
you did not do.
