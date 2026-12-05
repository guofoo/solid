# measure, second round: the new measure refines the kernel's figure and never replaces it

For the engineer of `measure` (the same engineer, the same branch, worktree
/Users/edwardtan/git/solid-new/.worktrees/v019 ). From review W, by a Codex reviewer, on
`096ab411`: **Hold.** The report is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-w-measure.md ; its 208
documents, its independent references and its logs are in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-w-work/ (`parts/`, `probes/`,
`logs/`, `windows/`). Read the report's nine findings and its section 3 whole before
anything else.

## What the review found, in one paragraph

A ball of radius 12 with a 3 mm drill through it reads **"volume 0 mm3, Mass 0 g, area
0 mm2"** on the branch and 7147.2 on `main` (the architect has looked at the reviewer's
picture of the window: it is so). A frustum whose two radii differ by 1e-7 has its
centre written 100 mm outside it. Two bores crossing 1e-5 off axis lose a hundredth that
`main` writes right, and the new figure is 4.2e-3 from the truth with a bound of 6e-9. A
bored block a million millimetres from the origin loses its third decimal. Of 184 exact
documents, 22 raw bounds do not hold the reference and 11 written ones do not. Three
causes: the retained region of a face is chosen by the sign that makes its area positive
(the two holes were taken for the sphere); a bound is two orders of one integrand
agreeing, which they do on a wrong region, and its leaf errors cancel by sign; and
**where the new figure and the kernel's disagree the window is anchored on the new
one**, widened until it reaches the kernel's, which throws away the far side of the
kernel's own bound. That last rule was the architect's (item 4 of your brief: "the
body's bound is their difference") and is replaced below.

## The rulings

1. **Refinement, by construction.** The window writes the new measure only where (a)
   the measure has checked itself (ruling 2) and (b) each written quantity (the volume,
   the area, each coordinate of the centre, each face's area) lies inside the interval
   the kernel's figure has on `main` (its value, plus and minus the bound `main` writes
   it with). Anywhere else the window writes **exactly what `main` writes**: the
   kernel's figure with the kernel's bound, the same characters. Nothing is ever
   anchored on a figure that failed a check, and no interval is widened round one. So
   no document can read worse on the branch than on `main`, and that sentence is a test
   (ruling 6). One function decides it, for every quantity; when it gives the kernel's,
   the engine's result says which check failed (for a test and the log), and the window
   says nothing: its digits are its statement.
2. **The measure checks itself by the divergence theorem before it is offered.** A
   closed body's faces satisfy identities that need no second opinion: the sum of n dA
   over all faces is zero, and the volume by x n_x, by y n_y and by z n_z are three
   integrals over the same faces that must agree. Each holds within the bound the
   measure claims, the claimed volume bound is never smaller than the spread of the
   three, and a body that fails is not offered (ruling 1 then gives `main`'s digits).
   The centre likewise: inside the body's box, and its two integrands agreeing. **An
   error bound never cancels**: it is summed in absolute value leaf by leaf, not after
   a face's signed sum (review W, section 3: 2.3e-5 against 2.6e-6 on the cap). Show in
   the hand-back which of the review's wrong figures closure catches alone, with its
   three volumes: the drilled ball, the ball cut by a plane (at z = 3 and at x = 3), the
   bores crossing 1e-5 and -1e-5 off axis, the three drills that gave a negative volume.
   One it does not catch is said, with what did.
3. **The retained region of a face is decided, never guessed from a sign.** It is the
   side the kernel's own orientation of the face and its loops gives, or the side that
   holds a point known to be on the face (a facet of the face in the display mesh is
   one). On a closed surface (a sphere, a torus, a cylinder's whole turn) the loops
   alone cannot say, and "the sign that makes the area positive" picks the smaller
   piece. Closure (ruling 2) then confirms the choice; it does not make it.
4. **An iteration that has not converged has no answer.** Newton onto two surfaces at
   its step limit, the walk to the nearest point of a surface at its fifty steps
   (review W: a point returned 10.38 mm from where it started), a point moved further
   from the kernel's fitted curve than a fitted curve can be off (say what figure you
   take and why: the kernel fits to 5e-6): each makes its edge unknown, and a body with
   an unknown edge is not offered.
5. **A body is measured where it is, not from the origin.** Every integral is taken
   about the body's own middle, in coordinates relative to it, and a cone is not
   integrated from an apex that may be a billion millimetres away; the rounding
   allowance counts the size of the numbers actually used. The table gains each of its
   rows again with the part placed at x = 1,000,000 (the same written characters as at
   the origin), and frusta whose radii differ by 1e-3, 1e-5 and 1e-7.
6. **The review's documents are the table, and "never worse than `main`" is asserted on
   every row.** The 208 documents in `review-w-work/parts/` with the reviewer's
   references (`logs/oracles.log`, `display.tsv`, `final-display.tsv`, and section 2 of
   the report) become rows, generated from one list, beside your 120. On every row:
   (i) the written interval holds the reference; (ii) the characters written are the
   same as the kernel's figure with the kernel's bound would give through the same
   formatter, or have more decimals and still hold the reference: never fewer, never a
   digit different that `main` has right. (ii) is computed in the one build, from
   ruling 1's fallback, with no second binary. Rows that are the kernel's own fault and
   wrong on `main` too are listed by name with the reason and assert today's figure, so
   that the kernel's repair shows as a change: the review's findings 5, 6 and 7 (two
   tools or two faces closer than the kernel keeps apart).

## Not this round's

- **Findings 5, 6 and 7** are the kernel's fault 5, which another engineer is repairing
  in the kernel now (decision N-109). The allowance for close drills in `digits.rs`
  stays as it is: not extended to Booleans or to the area, not removed.
- **Finding 8** ("The cut removes no material" beside a volume that fell by 0.0002) is
  on `main` and is a sentence, not a measure: it goes in the changelog's known problems
  with the reviewer's case.
- **Finding 9** (the facets' estimator for an approximate body: "about 1580" for
  1579.14 with a bound that misses) is the piece already listed after the tag.
- **The formatter's contract** ("a number rounded to its step is within one step of the
  truth") is not changed in this round. Say in one sentence what it would cost to write
  only a digit that both ends of the interval round to.
- The quadrature takes no stop from a build that has been superseded (the review's cost
  section): repair it if it is under half an hour, else list it.

## Done means (decision N-103)

Each ruling's test fails with its repair taken out, shown in the hand-back as counts of
rows: the fallback of ruling 1 put back to "widened round the new figure"; closure off;
the sign rule back; the convergence checks off; the origin as the frame. The reviewer
does each again.

## This is the last round for this measure (decision N-110)

The tag of v0.34.1 does not wait for this branch. If the next review finds one document
on which the branch writes a digit wrong that `main` writes right, the measure is
shelved as it stands and the window keeps the kernel's figures and bounds. So choose the
plain way at every turn: a body that fails a check reads as it does on `main`, which
costs nothing; a clever rescue of such a body is not wanted.

## Rules

All the rules of your first brief stand
(/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/measure-brief.md , "Rules that are
not negotiable"): nothing under `vendor/` changes; no kernel type leaves the engine; the
UI thread never blocks; offline builds with `CARGO_BUILD_JOBS=6`; by hand the app is
started only hidden, with `--remote`, a file path and private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`, on a COPY of a file in your scratch folder, and stopped with
`solid-remote N quit`, never kill or pkill; the demo scripts and the tests start it
their own way, and that is allowed: run `tools/gate/demos.sh` against
`./target/release/solid` itself, wrapped in nothing; never Open, Import STEP, Save As,
Export STL or Export STEP in a window, never Save a document with no path; a test waits
for a fact and takes its folder from `TempPlace`; never touch a process you did not
start. Run the engine's tests, the model's `measure_table`, the app's whole test crate,
`tools/gate/volumes.sh` (every line that differs from `main`'s table listed, old and
new, with which is nearer a hand figure) and `tools/gate/demos.sh` on every demo.
Changelog: rewrite your piece for what a user now reads, and put findings 8 and 9 and
whatever is left in the one list of known problems. Before the hand-back: `git merge
main`, then build every target (`cargo test --release --offline --no-run`). Honest
reporting: a failure is a failure, a skipped check is skipped. About three hours.

## What to hand back

Your final message, at most 350 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commits; the table's rows (yours, the review's, the placed and
the frusta) and, of them, how many are written by the new measure and how many fall back
to the kernel's, by which check; the nine findings, a line each (repaired, with its
figure before and after on the window; or not this round's); the review's wrong figures
against closure alone; rows failing with each repair taken out; the lines of
`tools/gate/volumes.txt` that differ from `main`; CPU on the volumes table; tests and
demos; every expectation of text that changed, old and new; what is left.
