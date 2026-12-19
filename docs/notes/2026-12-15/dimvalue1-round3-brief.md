# dimvalue1, round 3 (brief for a fresh Codex engineer), 2026-12-15

You are taking a branch its author can no longer work on (decision N-404), at its third
round on one class of fault (so by the rules it would have come to a fresh engineer
anyway). **You own the branch from here and sign for all of it.** A reviewer who wrote
none of it reads it after you.

The work: when a person places a dimension in a sketch, the app asks for its value. What
is typed, where, how it is sent and what the bar says of it are ruled by a handful of
laws. Two reviews found the code right in each case its tests named and wrong in the
case beside it. This round is not three more cases: it is the table that has all of
them.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, on branch
  `dimvalue1` at `bbd29610`, clean. Commit there, on that branch.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`.
  Write `report.md` there as you go.
- The main checkout, `/Users/edwardtan/git/solid-new`: read there, never edit it.

## Read first (in the main checkout)

- `AGENTS.md`.
- `docs/DECISIONS.md`, the rows: **N-357** (the eight laws of Dimension's ask), N-373
  (the gate of Edit Sketch and the ask), N-391 (a diameter across a centreline),
  **N-393** (laws A, B, C and law 5 completed), **N-401** (round 2 in; which function
  writes the number), **N-405** (this round's three laws and what the tables must be).
- `docs/notes/2026-12-15/`:
  - `review-bn-dimvalue1-report2.md`: **the review you are answering.** Its three
    findings with their steps, and its section "What the tables prove", which is as
    much your work as the findings. Its scripts are in
    `review-bn-evidence/second/` (`focus.py`, `blocked.py`, `beyond.py`, `matrix.py`
    and the rest) and its whole folder is
    `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/second/`.
  - `review-bn-dimvalue1-report.md`: the first review (four findings, now repaired).
  - `dimvalue1-round2-message.md` and `dimvalue1-round2-handback-opus.md`: what round 2
    was asked and what its engineer says it built (where the ask lives, its one end,
    the tables and their counts).
- On the branch: `app/src/dimensions/ask.rs` (the ask: `open_ask`, `end_ask`, `AskEnd`,
  `whole_label`), `app/src/dimensions/ask_ends.rs` and the table of placements (the
  tests), `app/src/dimension_edit.rs` (the worker's path; the line is 64 curves or
  constraints), `app/src/save_hand.rs` (Save taking a field).

## The three laws of this round (N-405)

**Law O, one opening.** Text standing in Size when an ask opens is the ask's text. Both
fields show it, not yet taken; the ask's sentence names it, so that nothing is adopted
or dropped in silence; from there laws A and B apply as to text typed after the opening
(Return, Tab, a click, Save take it; Escape keeps the stored value and says so).
- The fault: with Dimension in hand, type 18 in Size, place the length. Size is emptied
  by `open_ask`, Value shows 10 and nothing says what became of 18. `main` keeps 18 in
  view.
- A field cannot know under which tool its text was typed, so there is one rule for
  all of it. Find what `main` does to Size's text at a change of tool (is text typed
  under Line still there when Dimension is taken?) and say so in the hand-back; the
  table has that cell whatever the answer.
- A reference dimension asks nothing (law 7): text standing in Size stays as it was.
- The sentence is yours to word, under the bar's rules (decision N-369): the stored
  value, the text that is typed, what Return and Escape do.

**Law R2, one refusal.** A refusal is the same on both paths, from one function. The ask
stays. Both fields hold the typed text. The focus is in the field the text was sent
from, with the text selected. The bar says the value stays (law 3's sentence). The
stored number is unchanged.
- The fault: on 64 curves and more, a refused 0, −3, `abc`, `1/0`, or a value the sketch
  cannot reach, puts Value back to the stored number and the focus on the canvas, while
  Size keeps the refused text and loses it at the next click in Size. On a small sketch
  both fields keep the draft with Value selected: that is the behaviour to have on both.
- The changelog's open item "a refused zero on the worker put back as 10" closes.

**Law C2, one receipt.** Every end that takes text (Return, Tab, a click, Save, a
command), on either path, writes its receipt through the one function. And that
function and the Value field take the number's text from **one call**, so a sentence
cannot disagree with its field.
- The fault: on the worker's path, Save with `0.000000001` typed says "Length 1 = 0 mm …
  Saved" while Value and the file hold 0.000000001; with `12.3456789` it says 12.346.
- Which function that one call uses is the Value field's own on your base
  (`fields::full_number` today). Another branch (`finishsay1`, decision N-396) gives
  every field one function of at most six decimals and removes `full_number`; whichever
  of the two merges second changes your one call and the long numbers' expected texts.
  Do not anticipate it: build on what your base has, behind one call.

## The tables: this is the round

The reviewer's reading (its "What the tables prove") is that the tables prove less than
they claim. Answer each point:

- **Lists from the code, not copies.** The ends, the two paths, the fields and the click
  targets are iterated from the lists the code itself dispatches on (the enum's own
  list of its variants, checked by an exhaustive match so a new variant cannot compile
  without its row). If a list has no place in the code to come from (the six click
  targets), give it one, or say why it cannot have one.
- **Every end with text typed and without**, not five of ten. For each: what became of
  the text (taken, and said; or dropped, and said), the one reason recorded, and the
  number in the saved file.
- **One table that is the product**: openings (text standing in Size; none) × the field
  typed in (Value; Size; the canvas) × what is typed (a number; each kind of refusal:
  zero, a negative, text, an expression that fails, a value the sketch cannot reach;
  the two long numbers 0.000000001 and 12.3456789) × how it is sent (each end that
  takes text) × path (at once; the worker's). Each cell reads **both fields' texts, the
  focus, the bar whole against a sentence written by hand, and the number in the file
  as saved**. Cells that cannot happen are left out with the reason in the table.
- **A cell on the worker's path proves it ran there** (`worker_seen`), the refused cells
  among them.
- **Expected texts and numbers are written by hand**, not taken from what was built
  (decision N-386). Where round 2's cells take their expectation from the result
  (the tree row's picks, the value after an end), write it.
- Say the size of each table and how many of its cells are red on `bbd29610`, in a
  commit of the tables alone, before the repair.

## Evidence

- **Tables first, red, as their own commit; then the repair.** Each law's piece taken
  out alone fails its cells on content, not on a panic or a compile error; the tree is
  restored each time.
- **On hidden windows**, the reviewer's three findings by its own steps, each saved and
  the file read: 18 in Size before placing (and typed before the line pick; and with a
  Save between); the four refusals on 64 curves from each field, then a click in Size,
  then a corrected value and Return; the vertical line fixed at the bottom with the
  distance it cannot reach; Save and Cmd-S with each long number typed in each field
  on 64 curves. Every text read whole (`json=1`), fields read back after typing.
- **What round 1 and round 2 found to hold still holds**: the four sequences of round 1
  ([12, 20]; 14 on 64 curves by Return and Tab; 12 after Save; 24 after deselecting)
  and the tester's steps saving 12.
- **The demos' diff stays empty.** If a step fails, stop and say which.
- **The changelog's piece** says what is now true, in a person's words, and its "Still
  open" loses the item law R2 closes and keeps what is still open.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can
stop, each waited for before you hand back.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::`
- `cargo test --release --offline -p solid -- visit::` (Save taking a field has recorded
  cells in `app/src/visit/tests/savehand/`: a record's line changes only where a ruled
  law changes its sentence, and you name each such line)
- every other module in which a test types into Size or a dimension's Value (find them
  with `git grep`, list them, run them)
- the source guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport` if you touch the view
- `tools/gate/demos.sh`

**Not yours:** the app's whole crate and the volumes. The architect has them run on your
final head. The whole run of `bbd29610` is going on another machine as you start; if it
shows anything, it will be sent to you.

## Hand back

Your last message is the report, in full, and the same text in your `report.md`: the
head and commits; each law with the one function that holds it; what `main` does to
Size's text at a change of tool; each table's lists and where each list comes from, its
size and its red count on `bbd29610`; the cells left out and why; each take-out with
its failing line; the windows with the saved numbers; the reviewer's points on the
tables, each answered; the changelog; the demos' diff; each run's command, passed,
failed, ignored and seconds; what you did not run; the tree clean, every hidden window
ended with `quit` and seen gone, nothing of yours running. Times come from `date`.
