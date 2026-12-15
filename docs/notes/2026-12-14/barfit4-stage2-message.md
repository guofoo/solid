# barfit4, stage 2: the repair (message to the same Codex engineer), 2026-12-14

Your measurement is accepted as the ground. The ruling is decision N-355 in
`docs/DECISIONS.md` on `main` (read the row; `git -C /Users/edwardtan/git/solid-new show main:docs/DECISIONS.md`
if your checkout does not have it yet). Stage 2 is the repair, on branch `barfit4` in the
same worktree, under three laws. Where a law's words below differ from the words you
proposed, mine stand unless a word proves untrue or does not fit: then say so in the
hand-back and use the nearest words that are true.

## Law A: the closing words say where the rest is from where the person stands, and doing what they say shows it

| Of the pieces left out | The closing words |
| --- | --- |
| every one belongs to the row Properties is showing | The rest is in Properties |
| some belong to it, some to other rows | The rest is in Properties and at the other marked rows in the tree |
| none belongs to it, and that row is itself marked | There is more: select another marked row in the tree to read it |
| none belongs to it, and no marked row is shown | There is more: select a marked row in the tree to read it (as now) |

- "The row Properties is showing" is what the panel shows, not the selection: a tool's
  picks, a heading, several rows selected are not it.
- A row whose piece can be left out carries a mark in the tree. List the kinds that have
  none today from the code (the Union whose bodies do not touch, the two of the reversed
  bracket, whatever else `row_notice` and the health can say of a row that the tree does
  not mark) and give each the mark. If a mark for a kind costs more than naming the row,
  the closing words name that row instead ("…and at Union 1"): say which you chose and why.
- The fit prices the closing it would use at each prefix: the words now differ in length.
- Unchanged: the pieces in their order, each whole or not at all, three lines (N-283).
- `StatusPieces` learns whose each piece is; hover, a worker's update, a resize and a
  change of the hint keep that.

## Law B: the readout belongs to the answer of the Finish that made it

1. It stays until the person's next input. Nothing that arrives for the same act takes it
   away: the health recomposed, a worker's report, the face's answer. It ends when the
   person does something else, or when its sketch is gone or changed (Undo, a deletion).
   Not at a redraw, a resize, a hover or another take of the same answers. Do not simply
   remove the reset in `show_status_keeping`: it also ends old answers that should end.
2. It is made wherever the bar says the finished sketch's summary: the toolbar's Finish
   and the exit by a click on another row. Placement as N-330 has it.
3. An answer that amends a status replaces its own part only: the face's answer
   (`take_sketch_hint`) replaces the summary it answers and keeps the rows' pieces and
   the closing words. Look for any other writer of an answer that drops the pieces.

Not in this piece: an exit by a feature's press (Extrude, the cuts, Revolve, Rib, Hole,
Sweep, Loft). The bar says the feature's words there and no readout; it is listed in the
changelog. If part 2 turns out to need those exits' machinery, stop at parts 1 and 3,
say so, and I rule again.

## Law C: a creation's receipt names its feature once

"Created Fillet 2, which runs on round the edges tangent to the pick: 7 edges, 141.115
mm in all" (the picks, where there are several), and the receipt of a run that is not
known in the same way: the name once, no pronoun with two meanings. The panel's and the
row's words are unchanged: only the receipt after "Created". `unsaid_run` builds its
second receipt from typed parts, not by cutting a sentence at ". How far ". Redo's
answer followed by the selection's sentence stays as it is.

## The tables

A repair is done when its test fails with the repair taken out. Each law has a table
generated from the lists that define its class, built of real documents, **entering
where the window's inputs enter** (decision N-348; your own section on what the present
tables hold says why): a Count typed in the field and left through the field's exit, a
real click on a row, the toolbar's press with a field in hand, a chain ended by Escape.
No table sets the state behind the place where the window makes it.

- **A:** the kinds of notice a row can carry (from the code's lists) by one, two and
  three such rows, by what Properties shows (the row left out, another marked row, an
  unmarked row, nothing, several rows, a tool's picks), at 760, 1000 and 1320. Each cell
  asserts the closing words by the law **and then follows them**: "in Properties" is
  checked by finding the left-out words whole in the panel's text; "select another
  marked row" by selecting each marked row and finding the left-out words of that row.
  The expected words are not taken from the function that makes them. `bar_fit`'s cells
  that expect the false sentence change to the law, and the hand-back names each.
- **B:** sketches (fully defined, under-defined, closed outlines with an open path) by
  the two exits, by what stands on the bar (nothing, a receipt, one and three rows'
  notices), by which answer arrives after the Finish and in which order (none, the
  health, a worker's report, the face's answer, two of them), at the three widths. The
  worker's answers are held and released by the test, not waited for by the clock.
  Asserted at the first draw, after each arrival and after the next independent input:
  the readout's presence, its words whole or cut by N-330, its line; the rows' pieces
  and the closing words still there after the face's answer.
- **C:** `finish/reach_table.rs` follows the receipts; one cell at 760 on review BJ's
  stack (`docs/notes/2026-12-14/review-bj-evidence/parts/`) asserts that the third
  notice is shown after the Chamfer and the room the hint has.

## Before you hand back

Commits on `barfit4`, one or more per law, the marks of law A as a commit of their own.
Merge `main` first if it has moved (it will have `chainsay1`'s merge and documents). Then,
each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop:

1. each repair taken out alone, its table failing on content (cells failing, a sample of
   the words), and put back;
2. the three tables, `bar_fit`, `bar_history`, `finish::reach_table`;
3. the guards that read the sources:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
4. **the app's whole crate once, on the head you hand back**
   (`cargo test --release --offline -p solid --no-fail-fast`; about three hours at four
   threads; decision N-342); the model's whole crate too if you changed a file under
   `crates/model`;
5. `tools/gate/demos.sh` (all 34) and `tools/gate/volumes.sh`;
6. on hidden windows: the three by-hand and review cases replayed (Count 6 at 760 with
   the pattern selected; Sketch 3 at 760 and Sketch 6 at 1320 finished for the first
   time; the stack's Chamfer at 760), the face's answer with three failed rows, and one
   step to the side of each.

A changelog piece under "v0.34.6 (in work, untagged)": what a person now reads, in plain
words, and under "Still open" the exit by a feature's press. Nothing under `vendor/`.
The rules of your brief hold (hidden windows only, `quit`, no `--help`, no bare short
word as a command).

## Hand back

The head; per law what changed and where; the kinds that got a mark or a name; each
put-back's failing cells; each run's command, passed, failed and ignored, seconds; the
words of the replays; `bar_fit`'s changed expectations; what you did not do or could not
make hold, and anything in the laws that the code made untrue.
