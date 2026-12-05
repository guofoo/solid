# holes6, from its review: a seat on a round face, the case left open, and the table

From the architect, for the engineer of `holes6` (the same branch, your worktree
/Users/edwardtan/git/solid-new/.worktrees/v017 ). Review R, by a Claude reviewer who
wrote none of it, on `1307bfba`: **held by one finding, R0.** Everything else it tried
is right against hand figures: the six replays, 39 of 43 parts built to the side (three
of the four others are R0, one has no hand figure), six STEP round trips, seven
reopen-and-save checks, 34 of 34 demos; no loss of work. Its report, read it whole
before you start:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-holes6.md , with its probes
and parts in /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/ .

## R0, which holds the merge: a counterbore or countersink seeded on a round face loses every copy

A shaft of radius 15 with a counterbored Hole in its side (4 through 6, counterbore 8 by
2), a Circular Pattern of 4 about the shaft: `main` builds four ("about 27700"; by hand
27698.200); the branch builds one and says of each of the others "is over a lower face
or an opening, with no face at the seed's level for its counterbore or countersink to
seat on", which is false: each is on the same round face as the seed. A Linear Pattern
along the shaft does the same (by hand 27986.267), and so does a countersink. The cause:
`bindings.rs:1125-1146` asks for the ring on a PLANE face at the seed's level, and a
round face has none. The parts are `review-r-work/parts/roundseat-*.solid`.

**The ruling (it completes ruling 3 of your brief; it does not replace it).** A copy is
the seed's drill moved (N-104), so **a copy's seat is judged against the seed's own
seat, not against a plane**: it is whole when the part under the copy's ring is the part
under the seed's ring, moved as the copy was moved.

- On a flat face that is what you have: the flat face at the seed's level under the
  whole ring.
- On a round face it is the same face met in the same way: a Circular Pattern about
  the round face's own axis, a Linear Pattern along it, a Mirror in a plane through
  the axis or square to it. Those copies are built, and they are the seed's drill
  exactly.
- A copy that meets the part differently from its seed (a Linear Pattern ACROSS a
  shaft, so that the copy enters off the crown; a copy over an edge, a lower face or
  an opening) is left out, as ruling 3 says, **in words that say what is so**: "meets
  the round face off the line the seed sits on" is not "over a lower face or an
  opening". One function gives the words from what was measured, and no sentence is
  said of a copy that is not true of it.
- The seed is cut as the designer placed it, as today.

How the two rings are compared is yours (the entry of the ring along the drill's axis,
sampled for the seed and for the copy, is one way; the exact answer `ResolveInput::Seat`
gives is another): say in the hand-back what you compare, to what tolerance, and why a
seat that hangs 0.01 mm over an edge is not passed by it.

**Its table (decision N-103), generated from lists**: the recess (counterbore,
countersink) by the face the seed sits on (the side of a cylinder; a cone's side; a
ball; a flat face, as a control) by the repeater and the way it moves the copy (a
Circular Pattern about the face's axis; a Linear Pattern along it; a Linear Pattern
across it; a Mirror through the axis; a Mirror square to it), as real documents, each
asserting the count cut, the words for each copy left out, and the built volume against
a hand figure worked twice for the cells where every copy is built (the reviewer's two
are a start: 27698.200 and 27986.267). The table fails with the ruling taken out.

## The case you handed back as "No": copies closer than the kernel keeps apart

Three bores a millionth of a millimetre apart (`three_large_seats_retain_the_measured_
drills`, the one failing test). The kernel does not keep two faces apart that are closer
than about 1.5e-4 mm, and returns the first body without a word (another engineer is
repairing that in the kernel now, decision N-109; nothing under `vendor/` changes here).

**The ruling.** A copy whose drill is closer to another drill of its row than the kernel
can keep apart, and is not that same drill, **is left out as any left-out copy is**: the
row says "k of n cut" and, for that copy, how far it is from which copy and that this is
closer than two bores can be told apart; the copies that can be told apart are built,
the body stays exact, and the build neither errors nor falls back to triangles. The
distance below which this is said is ONE named constant in the engine, with a comment
that it is the kernel's and where it comes from, so that the kernel's repair changes one
line. The failing test's expectation becomes this ruling, and it passes. Cells for it in
the table: spacings of 1e-3, 3e-4, 1e-4, 1e-5 and 1e-6 by plain, counterbore and
countersink, by Linear and Circular, each asserting the count, the words and the volume
(the volume of what was built, against the closed form for that many bores).

## The rest of the review

- **R2 (the table hides how much a fault breaks, and two faults escape it): repair.**
  Every sub-table runs and reports every failing cell (collect, then fail once with the
  count and the cells), so that one wrong cell does not hide the 1,440 station cases
  behind it. A fault held only by a test outside the table gets cells in it: stations
  far from the origin (the reviewer's M3: the plane tolerance by the largest
  coordinate), and a row built as the window builds it, by the nested recipe (M6).
- **R3 (two demos check less than before): repair.** A demo checks the words that are
  said. `demos/v0.11.sh` checks the whole Linear Pattern status again;
  `demos/v0.31.sh` checks the words the build now says, one expectation each, not
  either of two. List each line of a demo that changed, old and new.
- **R1 (a selected failed Circular or Mirror row says its left-out copy twice): repair**
  (`app/src/combine.rs:292-296`): once, and beginning with a capital.
- **R4 ("Hole copy 2" where the seed is a row of four drills) and R5 (a Hole's own
  point off the part advises "check the pattern's spacing, count or plane"):** repair
  each if it is under twenty minutes (R4: name the drill by its point as well as its
  copy; R5: a Hole's own point is told to move the point), else list it under the
  changelog's known problems.
- The reviewer's note is kept as it is: every mesh Boolean in its stock's frame repairs
  a wrong figure on `main` far from the origin ("about 48000.48" for 48000.0128). Add
  its part as a test if none holds it.

## Done means

Each repair's test fails with the repair taken out, shown in the hand-back (R0: the
round-seat cells; the close copies: their cells; R2: the count of cells that fail under
the reviewer's M1, M3, M5 and M6, each put back by you). The reviewer does each again,
and review N's probes are replayed on your final head before the merge.

## Rules

All the rules of your brief stand
(/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/holes6-brief.md , "Rules that are
not negotiable"): nothing under `vendor/` changes; UI code reaches geometry only through
`engine`; the UI thread never blocks; a saved file opens and saves as the same bytes;
offline builds with `CARGO_BUILD_JOBS=6`; by hand the app is started only hidden, with
`--remote`, a COPY of a file in your scratch folder and private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`, and stopped with `solid-remote N quit`, never kill or pkill; the demo
scripts and the tests start it their own way, and that is allowed: run
`tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in nothing; never
Open, Import STEP, Save As, Export STL or Export STEP in a window, never Save a document
with no path; never touch a process you did not start; a test waits for a fact and takes
its folder from `TempPlace`. Run the engine's tests, the model's `hole_copies`,
`patterns`, `holes_from_planes`, `review_h_grid` and `sketch_holes`, the app's whole test
crate, `tools/gate/volumes.sh` (every line that differs from `main`'s table listed, old
and new, and why) and `tools/gate/demos.sh` on every demo. Changelog: bring your piece
under `## v0.34.1` up to date, known problems in its one list. Before the hand-back:
`git merge main`, then build every target (`cargo test --release --offline --no-run`).
Honest reporting: a failure is a failure, a skipped check is skipped. About two and a
half hours; if R0's table shows the ruling cannot be built in that, hand back "No" with
the table and what stands in the way, and with `main`'s behaviour for a seat on a round
face put back in the meantime (built as `main` builds it), so that the branch is no
step backwards.

## What to hand back

Your final message, at most 350 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commits after `1307bfba`; R0: what is compared and to what
tolerance, the reviewer's three parts on the hidden window (the count, the words, the
volume against the hand figure), the table's cells; the close copies: the constant, the
words, the cells; R1 to R5, a line each; cells and tests failing with each repair taken
out; the whole table's cell count and its CPU time; tests, volumes and demos; every
changed expectation of a demo or a test, old and new; what is left.
