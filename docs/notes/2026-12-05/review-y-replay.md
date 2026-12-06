Clean

# Review Y, the replay: `trim2` after its fifth round, at `3fc56c09` (read-only)

Reviewer Y, who held the fourth round and wrote none of the branch. Head `3fc56c09`, built in
`.worktrees/v016`; compared with the frozen `main` build `main-bin-5cf94c13` and, in the model,
with a private copy of `5cf94c13`. Faults were put back only in a private copy
(`reviewY/replay/branch`, `git archive` of the head, its own target). Work, probes and logs:
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewY/replay/`.

**Verdict: Clean.** Both faults of the class that held the fourth round are gone, in the window
and in the model. In this read I found no relation that a saved document claims and its
geometry does not keep. I found no Trim that cuts, constrains or changes what the person did
not click, no file that `main` opens and this branch reads differently, and no honest edit
refused. What I found is small: gaps in the invariant's own reach (the rest of the crate covers
each one), the retry's scope and cost, and one drag behaviour from round 4's Tangent at a point
that `main` refuses instead.

## Findings, worst first

1. **CONFIRMED (window and model). Small; not of the class; branch only (`main` refuses this
   drag).** A drag of a Tangent at a point of two circles can bring the circles to the other side
   of contact.
   - The part: `replay/parts/twocircles.solid`. Circle 1 is Ø20 at the origin, Circle 2 is r 6
     at (0, 16), and the Tangent is at (0, 10).
   - I dragged Point 3 in the hidden window by (+3, +4) mm, in 30 pointer moves
     (`tc-branch-up`). The point lands on (3, 14) as asked. Circle 2 shrinks to r 1.4, with its
     centre at (2.732, 12.626), inside Circle 1: the outside contact became an inside contact.
   - On the frozen `main`, the same part said with a plain Tangent and two Point on
     (`twocircles-main.solid`) refuses that drag ("The drag could not reach a constrained
     position").
   - The cause is round 4's rows (the second centre on the line from the first centre through
     the point), which keep no side of contact. The retry plays no part: this drag goes on its
     first move.
   - In the model, over 8,582 one-step drags that went, 552 changed the side. Line and round
     pairs flipped in 93 of 2,040, where the centre crosses to the other side of the line. A
     64-step drag flips as often (830).
   - It keeps every relation true, and Undo restores. It is a jump to another solution that the
     person did not drag to, so I list it for the changelog's known problems, not as a hold.

2. **CONFIRMED (model). Small; about the tests, not the product.** The invariant
   `tests/support/trim_check.rs` does not hold four of the six attacks. Each one is caught
   elsewhere in the crate. Counts are below.
   - Reordering the relations: the invariant compares them as a set.
   - Moving an uncut curve's point by 1e-9, 1e-6 or 1e-3 mm: "keeps its points" compares point
     ids only, never positions.
   - Silently dropping a relation that joins the cut curve to an uncut one: it counts as "of the
     cut", and any relation that goes excuses extra freedoms.
   - Adding a relation between a piece and an uncut curve (Equal): any new relation that names a
     piece passes, and the projected freedoms cannot see it.
   - Nothing forces a test through the invariant. Today every model test trims through it: the
     only `sketch_trim` call under `crates/model/tests` is in `trim_check.rs`. That holds by
     convention: a new test can call `Document::sketch_trim` directly. The app's Trim tests
     (`app/src/sketch_trim/tests*.rs`) trim through the app and never pass through it.

3. **CONFIRMED (reading and model). Small.** The drag retry is wider than its comment and
   lands on a pose that depends on the path.
   - It runs for any drag in a sketch that holds a round–round Tangent at a point, not only a
     drag of that point. 18 of the 90 drags it rescued were drags of the second circle's centre.
   - It runs on the UI thread. Interactive solves are there by N-025, and the window's preview
     solves from the press on every pointer move, so the retry can run in the window.
   - Where the retry is forced on drags that already went in one step (2,292 drags), it ends at
     the same pose to 1e-9 in only 116. In 2,162 it ends elsewhere (median 4.0 mm, at most 284
     mm), and 14 are refused.
   - Where it rescues a drag (90), the point lands on its target (within 1.1e-9). The rest of
     the figure lies a median 4.6 mm, at most 16 mm, from the pose a 64-step drag reaches.
   - So "ends where a single step would have ended" cannot be claimed. Every pose it lands on
     keeps every relation (0 of 8,680 fail `tangents_true`).
   - The doc comment of the engineer's test still says "retries through the midpoint".

4. **Observation. The lowest-id rule in a designer's hands.** The rule is predictable from the
   receipt, but not from the drawing.
   - The same three crossing lines drawn in another order tie the new end to a different line.
     A later drag of the vertical line's end then carries the trimmed line's end (to (4.770,
     −3.764), tilting the line) in one order, and leaves it in the other.
   - Delete the cutter after the Trim, and the window says "Deleted Line 2 and 1 relation". The
     new end, which stands where Lines 3 and 4 still cross, is then free and held by nothing. No
     word says so: 15 freedoms become 12.

5. **Observation, unchanged since the last read.** A T whose end merely lies on the line is
   joined to the piece (10 freedoms become 9). The invariant allows it as a shared end.

## My eight findings on the new head

| # | Probe | Now |
| --- | --- | --- |
| 1 | Window: `shared.solid` (Tangent clicks, then a Trim of an unrelated line) | **Gone.** Saved `tangent_at` (1, 2, point 2), file version 45, "Every relation and dimension stays". |
| 2 | Window: `three.solid`, click (846, 450) | **Gone.** One tie, Point on Line 2. 16 freedoms become 15. The receipt reads "…is held on Line 2 only". `main` still splits all three. |
| 3 | Model: one-step drags of the point over every pair and hold | **Gone.** 8,672 of 8,680 drags go. The 8 refused are all "That would shrink Circle 2 to nothing", with sizes deleted. See finding 3 for the retry. |
| 4 | My 61 files of the earlier rounds | **Changed by design.** 55 are version 43, and the branch and `main` refuse them in the same words ("This version of Solid does not read file version 43. Update Solid to open it."). The 6 others open the same as on `main`. |
| 5 | Window: Replace Reference, `replace-2-before` and `replace-8-before` (v45 fixtures) | **Still there, listed.** Refused, and Save keeps the bytes. The words still name "Diameter 1 = 6 mm". |
| 6 | Model: receipt lists a Point on as removed while it is written again | **Gone.** The engineer's test passes, and my lever receipts list only real removals. |
| 7 | Model: T whose end lies on the line | **Still there** (observation, 10→9). |
| 8 | Model: lever gap | **Unchanged.** 1.2e-9 mm before any cut (the solver's last digits). |

## Ruling 1: the invariant attacked

Read: every model test that trims goes through `checked_trim`, which `SOLID_TRIM_CHECKS` counts
at 742 Trims (721 `trim_meetings`, 11 `sketch_more`, 8 `part_references`, 2 `exact_profiles`).

Each mutation was put into `trim()` in the private copy, one at a time. The counts are the
mutated Trims that reached the invariant (`trim_meetings`, `sketch_more`, `part_references`).

| Attack | Invariant fails | Invariant passes | Tests failing elsewhere | Table cells failing |
| --- | --- | --- | --- | --- |
| Rewrite a field of an uncut relation (swap Parallel/Equal/Tangent/Coincident/Distance operands: same meaning) | 94 of 94 | 0 | 10 | bystanders 27/66, fates 65/189 |
| A value +1e-9 | 71 of 71 | 0 | 7 | 24/66, 46/189 |
| Horizontal ↔ Vertical | 3 (6 refused by the solve) | 0 | 2 + 3 + 1 | 6/66 |
| A new id | 265 of 265 (+3 sketch_more) | 0 | 14 + 3 + 1 | 66/66, 189/189, 8/44 |
| Reorder the relations | 0 | **548** | 1 (`a_tangent_at_a_point_made_elsewhere…`, by its list) | 0 |
| Drop an uncut relation, no receipt | 265 of 265 | 0 | 14 | 66/66, 189/189 |
| Drop a relation of the cut curve and an uncut one | 1 | **477** | 13 + 1 + 3 | cut-place 37/40, fates 42/189, 91/127 |
| Move an uncut curve's point 1e-9 mm | 0 | **690** | 5 + 0 + 4 | cut-place 8/40 |
| Move it 1e-3 mm | 0 | **684** | 6 + 4 + 4 | 36/40, 78/127 |
| A second tie (the fourth round's rule) | 39 of 39 | 0 | 3 | cut-place 30/40, fates 9/189 (the engineer's figures) |
| Equal between a piece and an uncut line | 0 | **304** | 9 + 4 | 24/40, 123/189 |

The bystander table's 66 cells do hold something beyond the 3 that fail with the repair out.
- A rewritten field fails 27 cells, a value 24, a new id or a dropped relation all 66.
- Reordering, a moved point and an added piece relation fail none of them.

Steps to the side of finding 1, each saved, reopened, and taken through Undo and Redo: the
person's Tangent at a point stays one, field for field, at version 45.
- a: a line through the shared end, cut at it, then on its other side.
- b: the Tangent's own line cut far from the joint, then in its middle (it moves to the piece:
  `TangentAt(5, 2, 2)`), and the arc cut far from the joint.
- b4: the line's piece at the joint cut away. The relation stays, held on the line's extension,
  as `main`'s plain Tangent does.
- c: an arc and an arc.
- d: Undo, then Redo, of finding 1's scene. Redo gives the same file.

## Ruling 2: one tie, the lowest id

- Two to five lines through one place: one tie each time, to Line 2. Freedoms −1 (8→7, 12→11,
  16→15, 20→19, 24→23). The receipt names the line.
- Near misses, with the third line shifted off the place:
  - At 1e-9 mm it counts as through the place.
  - From 1e-7 to 1e-3 mm it does not: it is neither named nor tied.
  - With the lowest-id line shifted 1e-6 to 1e-3 mm, the end is tied to Line 3 and the receipt
    says so.
- Construction line or reference edge as the lowest id: held, in the engineer's table (I read
  it). Undo then Redo gives the same file. Undo gives the sketch back, with the id counters left
  advanced.
- Cases I could not set up:
  - A closed curve crossing itself: no curve kind can.
  - Making a curve construction afterwards: there is no such command.
- Twenty-one Trims against a hand count, all as the hand count:
  - Line end cuts with 1–3 curves at the place: −1.
  - Middle cuts: 0.
  - A circle made an arc: 0.
  - An arc end cut: −1. An arc middle cut: 0.
  - A line end cut at a circle: −1.
  - Five star cells: −1.
  - The redundant list is empty in every one.
- The repair out (a second tie): 30 of 40 and 9 of 189, as the engineer says.

## The retry's bounds

- Code bound: 1 move, plus 2 for the straight-angle retry, plus 2+4+8 for this retry. That is
  ≤ 17 per solve, and ≤ 2 solves per drag (the held pose, then the free one).
- Measured over 8,680 drags (`RY_TO` counter):
  - 8,590 went on 1 move.
  - Rescued drags took 3 (79), 7 (7) or 11 (4).
  - Every refused drag took 1: in this set the retry never ran for a drag it then refused.
- It never ran outside two rounds (0).
- A sketch with no round–round Tangent at a point skips the block by its condition. I did not
  compare drags with `main` to the bit (see "Not run").

## Version 45 and files

- A branch file with a Tangent at a point, opened by the frozen `main`: refused, "…saved by a
  newer version of Solid (file version 45; …)". The file on disk is unchanged (sha the same).
- Version 43 is refused by both, in the same words.
- The branch saves its own v45 file byte for byte.
- `main` against the branch, in the model (solved points and radii to 1e-9, freedoms, redundant
  list, bytes on save):
  - 517 of 517 of my last corpus are the same, and 99 of 99 of my `t-`/`y-` files.
  - 968 of the 973 tracked parts at the head are the same. The other 5 are the branch's v45
    fixtures, which `main` refuses as newer.

## The lever

- I started from the designer's own drawn file (`docs/notes/2026-12-04/by-hand-9/parts/lever-trim-refused.solid`:
  Ø30 and Ø20 circles, four Tangents, Distance 80).
- In the hidden window I deleted the two chords the designer had added as a workaround, then
  made two Trim clicks on the inner pieces.
- The receipts name only the Point on rows that ends now hold. The sketch is fully constrained,
  "1 closed outline, area 2514.416 mm2", and all four Tangents and both Diameters stay.
- The saved file, edited in the model: 100 apart gives 3013.634 mm2, Ø36 gives 3474.982 mm2, and
  an extrude of 10 gives 34,749.824 mm3.

## The runs

Once each, one at a time, in `.worktrees/v016` at `3fc56c09`, between 20:14 and 21:21:

| Run | Result |
| --- | --- |
| Model, whole crate, `SOLID_SKETCH_COMPARE=1` | 768 passed, 0 failed |
| Engine | 444 passed, 0 failed |
| App, whole crate | 915 passed, 0 failed, 4 ignored |
| `tools/gate/volumes.sh` | 39 bodies, all as recorded |
| `tools/gate/demos.sh` | 34 passed, 0 did not |

## Not run, and why

- The lever was not drawn from a blank sketch in the window. I started from the designer's file
  of session 9 at the point of their Trim. The two size changes and the extrude were made in
  the model on the window's saved file, not in the window.
- Drags of sketches without a Tangent at a point were not compared with `main` to the bit. That
  part of "no other drag changes" rests on the code's condition and on the 968 parts that open
  and solve the same.
- The retry's cost was not measured in CPU time, only in drag moves.
- `exact_profiles` was not part of the paired mutation runs. The first, unpaired run showed it
  fails for a new id and for Horizontal ↔ Vertical.
- I did not re-run the engineer's "repair 1 out" (3 of 66). My mutations of the same table
  stand in for it.
- "A curve made construction later" and "a closed curve crossing itself": the model has no such
  command or curve.
