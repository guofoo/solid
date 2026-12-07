# `close1`: hand-back (in hand at 06:27; head `9d3e3ae6`)

From the solver's engineer (`aab6fa6ab45807002`, `.worktrees/v015`, branch `close1` from
`main` at `82fe5eba`), started 02:38 from `docs/notes/2026-12-06/close1-brief.md`
(N-157, ruling 1; ruling 1b added on the 7th).

**Can this be merged: Yes.** Branch `close1` is clean at 9d3e3ae6.

**Commits:**
- ff5d07b3: review Z's guard. `take_sketch_edit` refuses a copy that changed another row
  or another sketch's ids, or holds more than one step. 3 new model tests; all 3 fail
  with the guard out.
- cff11b94: rulings 1 and 1b, with their tables.
- 8f96b90e, 33067d5f: the changelog and the window figures.
- c12ce936: `git merge main` (sketch10). No conflicts; the merged tables were green
  before the cue was built.
- 9d3e3ae6: the 1b cue.

**What is traded:** the last length whose side is not parallel to the closing side: 12
for the shaft, 8 for the L, 20 for the typed rectangle. Cost: one more whole edit (3
where `solver1` left 2), only on a typed close whose lengths hold the closing side.
Review AF's heavy clicked close stays at 2.

**The cue (9d3e3ae6):** the closing click's cue now draws the closing side from where the
last corner will go, and says "... A click here closes the outline and moves the last
corner 1 mm to (-70, 10)". The cue and the close share one function, `squared_last`.
With the cue out, its test fails all four cells; the old cue drew the side from (-71, 10)
to (-71, -30), off the first corner.

**Tables, with the repair out:**
- Trade: 236 cells; 162 failure lines with the trade out.
- Clicked closes: 32 cells, 16 failing with the move out (AF's -70.5 among them). It now
  also checks the 16 closing-click cues.
- New: 4 cells through the window's click on review AF's two cases (as drawn and
  turned). They check the saved file.

**Changed receipts, old → new:**
- Typed square chain (9 cells): "2 horizontal, 1 vertical, 3 length" → "2 horizontal, 2
  vertical, 2 length. The last length, 20 mm, follows from the close and was not added".
- Designer's profile: "3 horizontal, 4 vertical, 7 length" → "4 horizontal, 4 vertical, 6
  length. The last length, 12 mm, …".
- Typed-chain inspections: 2 → 3.

**Window, before (main) → after:**

| Part | main | close1 |
|---|---|---|
| Shaft, after Length 1 = 12 | corner (95, 2), 64884.36 mm3 | square, π×20780 = 65282.30 mm3 |
| L, after 60 → 70 | 9360 mm3 | 11360 mm3 |

The brief's 65281.42 was an arithmetic slip.

**Runs:**

| Run | Commit | Result |
|---|---|---|
| App, whole crate | 9d3e3ae6 | 1039 passed, 0 failed, 4 ignored |
| Model, whole crate | 33067d5f | 828 passed, 0 failed, 4 ignored |
| File tests (`opens_as_main`, `sketch_file_roundtrip`) | 9d3e3ae6 | 3 and 7 passed |
| Every demo | 9d3e3ae6 | 34 passed, 0 did not |

The merge changed nothing under `crates/`, so the model run at 33067d5f stands.

**Open:**
- A Return close has no cue at the pointer; its status does not say that the last corner
  moves. This is listed in the changelog.
- In the Held test the closing side is held by a tie, but the receipt uses the ruled
  words "follows from the lengths".
- The cue decides whether the last corner is tied from the drawing's own record of its
  clicks, while the close decides from the relations. Both are held by the tied and free
  cells.

## The architect's reading (06:28 by the clock)

- Both rulings built as written, with the tables asked for; the hand figure corrected
  (my slip: pi x 20780 is 65282.30, not 65281.42). The change against `main` is ten
  files, 901 lines in and 59 out; a trial merge is clean.
- **The model's guard** (`ff5d07b3`), read by me: `take_sketch_edit` now also refuses a
  copy that holds more than one undo step, or on which another row or another sketch's
  ids changed, by comparing every other row of the copy with the document's; its one
  caller in the model turns a refusal into an error sentence ("The edit changed more
  than this sketch, and was not made."). Right in kind (the document answers for what
  it takes). Two things for the reviewer: the comparison runs at every sketch edit over
  every other row (its cost on a large document), and whether that sentence can be
  reached.
- **Decision N-164** rules two of the three things listed as open, as one commit on top
  while the review reads the rest: a Return close that moves the last corner says so in
  its receipt; where no trade is made the receipt names what holds the closing side
  and never a cause that is not the cause. The third (two sources for whether the last
  corner is tied) is the reviewer's to break.
- **The cost**: three whole edits on a typed close whose lengths hold the closing side.
  On a heavy typed sketch that is more than `main` paid before `solver1`: the reviewer
  measures it on the window and the changelog must give that figure.
- Review Z of `close1` started at 06:28 at `9d3e3ae6` (`review-z6-brief.md`,
  `.worktrees/reviewB`).

## The N-164 commit: hand-back (in hand at 07:03; head `48df4d13`)

**Can this be merged: Yes.** Commit 48df4d13 on 9d3e3ae6; branch clean.

**The two sentences:**
1. A Return close that moves the last corner: "… The last corner moved 1 mm to (-70, 10)
   so that the closing side is vertical". No move, or a click close, gives no sentence.
2. The Held cell: "… The closing side is already held, its last corner tied to Line 1,
   and was given no direction". "Follows from the lengths" is said only when the chain
   has nothing but lengths and directions. Otherwise: "The closing side is already
   held, and was given no direction".

**With each repair out:**
- Sentence 1 out: 6 of 32 clicked-close cells fail (the Return cells that move).
- Sentence 1 said on a click too: the 6 click cells fail.
- Sentence 2 out: the Held cell fails.

**Runs (on 48df4d13):**
- App: 1039 passed, 0 failed, 4 ignored.
- Demos: 34 passed, 0 did not.
- File tests: 3 and 7 passed.

### The architect's reading (07:03)

As ruled in N-164. Reviewer Z has the hash and reads it last. One thing I asked the
reviewer and still want answered before the merge: the middle form names a tie only of
the **last corner** to a curve or an axis; a closing side held by a tie on an earlier
corner, or by a coincidence with another outline, gets the third form ("already held,
and was given no direction"), which is true but names nothing; and a chain of lengths
and directions with such a tie elsewhere must not get "follows from the lengths". The
engineer's place is free.

## The N-168 repair: hand-back (in hand at 08:51; head `3f7afaa3`)

**Can this be merged: Yes.** `close1` is clean at 3f7afaa3. Commits: a24327c1 (code and
tables), 3f7afaa3 (changelog).

**F1 and F2 now, through the window's click:**
- **F1, typed side before:** cue "Segment 40.012 mm at -88.568 degrees, 4 corners. A
  click here closes the outline". Saved (-70,-30) (-40,-30) (-40,10) (-71,10). By
  Return: "… The closing side is 1.432 degrees off vertical and was not squared".
- **F1, parallel:** cue "Segment 40.012 mm at -91.432 degrees …". Saved as clicked.
- **F2:** cue "Segment 40.012 mm at -91.432 degrees …". Saved (0,0) (30,0) (2,20) (1,40).

**The L:** "Outline added: 3 horizontal, 3 vertical, 4 length dimension, 1 coincident
with the origin. The length of Line 3, 52 mm, follows from the close and was not
added". On the window, 60 → 70 gives 8160 mm3; the shaft stays 65282.2953.

**Each condition out, failing cells:**
- Clicked-close table (88): typed 8, line 8, tied 8, keeps direction and length 8,
  bound 24, square-already resolution 4. Parallel 0: the bound and the kept-direction
  check each catch it too.
- Window table (12): typed out 4, bound out 2.
- Old pick: 42 failure lines of 236 (all in the L and the U), plus the L's 8160 test.

**Expectations changed:**
- Every traded receipt: "The last length, X" → "The length of Line N, X".
- Traded length: the L's 8 → 52, the U's 10 → 30; the L 11360 → 8160.
- The 32 clicked cells are replaced by 88; the window table grows from 4 to 12.

**Runs on 3f7afaa3:**
- App crate: 1039 passed, 0 failed, 4 ignored.
- Demos: 34 passed, 0 did not.
- File tests: 3 and 7 passed.
- Model crate not run; it was not touched.

**Open:** the parallel condition, which no cell tests on its own.

### The architect's reading (08:51)

Built as N-168 rules, and the L now gives what the designer wrote (52 gives way, 8160).
The parallel check: by my reading of `close_square` it is what keeps
`squared_last` from dividing by nothing when the side before is exactly parallel
and carries no direction; with a direction on it the kept-direction check answers
first, which is why no cell needs it. A guard with no cell of its own is acceptable if
that is all it is; reviewer Z has been asked to find a chain only it catches. Review Z
has `3f7afaa3` to read last. The engineer's place is free.

## The first engineer's last hand-back (10:22): released after the third round (N-172)

`.worktrees/v015` is clean at `38709520`. Nothing it started is running: it stopped
its app-crate run with its own task's stop.

**App crate on `38709520`:** stopped with 1022 of about 1036 tests passed and none
failed (log `scratchpad/exact2/f8/n169-app.log`). About 14 tests were still running,
all of them over 60 seconds. The demos and the model's file tests were not run.

**On `5de03919`:**
- **Rule-outs** (failing cells): D bypass: 4 of 188. Path outside the one answer: 2 of
  18, and the 188 table stops at its first Path cell. Path off the list: 2 of 18, and
  the 188 table stops at its list check. Band out: 6 of 10; band by the angle alone: 2
  of 10. A move that reads 0 mm said: 8+2; not made: 20+2.
- **Window:** the D, the Path tool and 20.00001 / 20.0001 / 20.001 with the edit after
  all came out as the changelog says.

**For the next engineer:**
- **Cue:** for the Line and the Path it comes from `next_line`, then
  `click_closes_at`, then `closing_line`. The words are `on_curve_status` in
  `sketch_ui.rs`. `square_the_close` serves the add.
- **Tables in `close_tests.rs`:** 236 from `chains()`, 188 from `closing_tools()` ×
  `BEFORES`, 18 from the window table's `cases`. A cell is a new entry in one of
  those lists. The 7 close tests take about 6 s; the sketch module takes about 2 min.
- **Traps:** the Path's Return keeps the path open, so it is not a close. Window
  clicks land on whole pixels, about 0.3 mm, so a hair-off corner can only be typed.
  `run2.py` (the rule-out runner) edits the source files and restores them, so commit
  nothing while it runs.

**The architect's reading:** the whole crate was 1022 passed and none failed when
stopped, which is a fair baseline for the next engineer and not a pass. The engineer
built three rounds to rulings of mine that each left an edge; F2 was its own. Released.

## The fresh engineer's hand-back of the fourth round (received by 11:37): `55ecdec1` and `b5d4f334` (N-172, N-173)

**Can this be merged:** yes, once review Z reads it. Code is `55ecdec1` and the
changelog is `b5d4f334`, on `close1`. The worktree is clean and no app is running.

**F1 (harness, review Z's steps, 1000 mm):** the cue is "Segment 1000 mm, 0.008 mm off
vertical, 4 corners. A click here closes the outline". By Return the receipt adds "The
closing side is 0.008 mm off vertical and was not squared". The saved file keeps every
corner as drawn and has no Vertical.
- **F1 on the hidden window:** run on a crafted fixed line, 0.001 mm off over 120 mm.
  The cue and the receipt read as above with those figures, and the corners are saved
  as clicked.
- **F1b (harness):** same words and file as F1.
- **F1b on the window:** not reached. The click lands on the Vertical axis, not on the
  fixed line.

**F2 on the window:**
- **Two corners:** the cue is "Segment 30 mm, horizontal, 2 corners", the same as the
  `3f7afaa3` code's binary. The click says "A path needs at least three different
  corners" (before: "Outline 1: …") and the path goes on.
- **An arc and two corners:** closes a D, as you ruled.
- **Three corners:** closes.
- The cue and the click now ask one test: the engine's `validate` of the outline the
  click makes.

**F3:** `rz9_rounding_edge` covers 96024 closes, with no disagreement.

**Each rule taken out, counted in failure lines:**
- **(1) back to the angle rule:** 164 of 182 hair cells, 8 lines of the 12 band cells,
  10 window lines, 41484 rounding positions.
- **(2) the cue's distance words out:** 36, 2, 4 and 41490.
- **(3) the old two-corner rule back:** the Path cell, plus 28 hair cells (a close that
  would retrace its side is promised).

**Expectations:** no old value changed. The band table moves from 10 to 12 cells with
the cue checked word for word. **Tests added:** five; none lost by name.

**Runs on the final head:** app crate 1046 passed, 0 failed. Demos: 34 passed. Model
file tests: 3 and 7 passed. Sketch module on `55ecdec1`: 300 passed.

**Open:** the changelog's older rule-out counts are not reruns of mine.

**The architect's reading:** from the brief to the settled code in 22 minutes and to
the whole runs done in 75, with one question asked before building (N-173). Two things
it mentions that nobody ruled on went to the reviewer: the Path's refusal lost its
"Outline 1:" prefix, and the one test changed the Line's cue where a close would
retrace its side (28 cells). The review is review AK's (Fable 5.2, N-174), not review
Z's as the hand-back says; it has run since 11:13.
