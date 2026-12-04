Your centreline repair (v0.33.13) was read and run tonight by a reviewer of the other
kind and it stands as a class: 31,138 typed edits over 60 set-ups, and the centreline
never moved without the window saying so; against the v0.33.5 baseline of 2,384 edits
nothing changed but what should, and the solve's CPU went from 70.2 s to 52.3 s. A
designer then drew a shaft with the centreline off the origin, at a slant, with two
diameters, and stepped a dozen values each: a true cylinder every time. v0.34 is tagged
with it. Thank you.

The same designer's eighth session (docs/notes/2026-12-03/by-hand-8-on-v0.34.md; files
in docs/notes/2026-12-03/by-hand-8/parts/ and pics/) put one thing of yours at the top of
"what I reached for and did not find", and the reviewer left three small faults
(docs/notes/2026-12-03/review-j2-codex-written-repairs.md, probes in
docs/notes/2026-12-03/review-j2-probes/). This follow-up is those.

**You are in /Users/edwardtan/git/solid-new/.worktrees/audit , on a new branch
`sketch8`** made from `main` (which holds the tag `v0.34` and tonight's notes). Edit
files only there and in your report folder; tools may write where they normally write.

## What to do, in this order

**1. A projection is not a centreline, and the notice tells the truth.**
- The tester saw "Line 4, a centreline, moved 10 mm" about a line that is the projection
  of a side face of the part (a reference the sketch made, v0.33.10), is not a
  centreline, and did not visibly move. A projection follows the part: the solver cannot
  move it, and the notice of v0.33.13 never names one as something that "moved to make
  room". Find what really happened in that sketch (`sheave-built.solid`,
  `sheave-rc2.solid`) and say so; then make the notice name only what the solver moved,
  by what it is.
- After Undo the notice still says the centreline "moved 1.5 mm to make room" (the
  reviewer's N3; probe `zz_review_j_channel.rs` and its own test). After Undo and after
  Redo the words are true of what that step did.
- A typed value between two accepted values can be refused "exceeds the absolute
  tolerance ... conflicts with" another dimension: 3 of 48 edits on the channel sketch
  (13.9, and 12 at plus and minus 10 %). The tighter retry you gave to a value typed
  back is the repair; the class is every typed value. It is older than this batch
  (v0.33.5 refused 5 of the same 48). The reviewer's scan is the test: 0 of 48, and no
  edit refused that the baseline accepted.
- A radius dimension is listed as a "Distance" in the sketch's list of dimensions: it
  reads as what it is.
- The engineer of Revolve Cut (Claude, branch `revcut2`) is repairing at the same time a
  Revolve Cut that counted projections as centrelines ("3 centrelines" where the person
  drew one) and took one as its axis without asking. You may meet in how a projected
  line is told from a drawn one: there is one answer in the document for "is this curve
  a projection", and both of you use it. Name in your hand-back any shared function you
  changed.

**2. A cylinder's outline as a reference in a sketch** (the first of "reached for and
not found": twice, and it cost design intent). The designer sketched a groove's section
on a plane through a sheave's axis and wanted its top on the rim. The rim seen from the
side is no edge of the part: it is the outline of a round face. So the groove could not
be tied to it, and rim 80 to 100 left the groove where it was, cutting the rim off.
- In a sketch on a plane parallel to a cylinder's axis (through the axis or beside it),
  each of the two straight outlines of the cylinder is a reference: it snaps, a point
  can be placed on it and is tied to it, a dimension can be measured to it, Convert
  makes a line of it, exactly as a projected edge of v0.33.10 does. It is held by the
  round face's lasting name and which side, so it follows the part when the radius
  changes, and it says in words what it is before the click ("the outline of the round
  face of Revolve 1").
- A cone's two outlines in a plane through its axis, if they come from the same code. A
  ball's and a torus's outlines are left out and said.
- The test is the designer's: the groove tied to the rim's outline, rim 80 to 100, the
  groove follows, the volume is the hand figure (state the closed form, check it twice).
  And file round trips: a new file version if the file needs one; an older file opens
  and saves as the same bytes.
- Through the seam: `app` asks `engine` what is under the pointer and what a name
  means; no kernel type in `app` or `viewport`; no change under `vendor/` (if you think
  one is needed, stop and hand back "No: needs the architect's review", decision N-085).

**3. Collinear** (reached for once): a relation between two lines, and between a line
and a reference line (a projected edge, an outline, a sketch axis), in the list where
Parallel and Coincident are; counted correctly in the degrees of freedom; refused in
words when it adds nothing.

**4. Another sketch's line or point as a reference**, only if the timebox allows: a
line of another sketch of the same part, seen in this sketch's plane, snaps and can be
dimensioned to. If it does not fit, leave it out and say so in the changelog's left-out
line.

## Rules

Those of your earlier briefs, unchanged: edit files only in the worktree named above
and in your report folder; the platform (`../mp/makepad`, `../mp/relax`) and the old
project (`../solid`) are read-only; no network, no installs, no external crates;
offline builds with `CARGO_BUILD_JOBS=6`; the app only with `MAKEPAD_HIDE_WINDOWS=1`,
`--remote`, a file path and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own, stopped
with the remote client's `quit`, never kill or pkill; never Open, Import STEP, Save As
or an Export button, never Save a document with no path; a test waits for a fact up to
`tools/gate/hang-seconds` and takes its folder from `TempPlace`; commit on `sketch8`,
never on `main`, never push. Five engineers share the machine: run what you touch as
you go; before the hand-back `git merge main`, build every target
(`cargo test --release --offline --no-run`), and run once the whole suite, the model's
tests with `SOLID_SKETCH_COMPARE=1`, `tools/gate/demos.sh` and `tools/gate/volumes.sh`.
Changelog: an entry at the top headed `## v0.34.1 (the sketch): ...`, with what a user
can now do and what was left out; the architect numbers it at the merge.

## What I want back

Your final message, leading with "Can this be merged: Yes" or "No" and why, in at most
300 words: for part 1 the cause of each fault in a sentence; for part 2 what can be
picked, how it is held, the designer's test with its volumes, the file version; what
was left out; the counts of the runs; the shared files you touched. Timebox: about
three hours by the clock; part 1 and part 2 matter most, in that order.
