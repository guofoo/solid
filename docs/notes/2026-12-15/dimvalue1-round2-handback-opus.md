# dimvalue1, round 2 (N-393): the engineer's hand-back, 2026-12-15, 21:10

The Opus engineer's last message, kept as it came. Its records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/round2/`.

---

dimvalue1, round 2 (N-393): hand-back

**Head and commits.** Branch `dimvalue1` in `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`. The head is `bbd29610`. The tree is clean.
- `141d49ad`: merge of main at `2c75ef29`. It built clean before anything else.
- `f664133c`: red first. The tables only, on the code as reviewed.
  - Correction to this commit's message: it says "72 of 78 cells red". The measured figure is 44 of 72 cells, plus all six sequences (counts below).
- `11471cce`: the repair. It includes the savehand record's two lines and the changelog.
- `c9fbedb6`: the view's test of a label click.
- `ab96d832`: the ends table selects a deselected dimension again, then types a digit and saves.
- `bbd29610`: Tab's take stops on a refusal. Found by the guards at the final runs.

**The ask's one place and one end (law A).**
- The place is `App::ask: Option<Ask>`. `App::ask()` returns it unfiltered; selection never finds it again.
- The end is `end_ask(cx, reason)` in `app/src/dimensions/ask.rs`. It takes the Option, empties Size, puts the stored value in Value, and matches `AskEnd` with no default arm.
- Where each reason is reached:
  - **Answered**: Return or Tab, reached. At once, in `commit_fields` → `ask_answered`. On the worker, in `finish_dimension_edit` → `ask_worker_answer`, after `commit_sketch_edit` and `document_changed`. Tab arrives through `ask_window_event` → `ask_take`.
  - **Kept**: Escape in Value or Size (`ask_answered`), or Escape on the canvas (`ask_kept`).
  - **TakenByClick**: typed text blurred by a batch with actions. At once in `ask_answered`; on the worker in `ask_on_worker`, whose answer becomes the click's receipt.
  - **TakenBySave**: `save_hand.rs` `enter_save_field`, on both paths. I chose to end the ask at every Save, typed or not.
  - **TakenByCommand**: `commit_fields(None)`, for example the close request.
  - **Deselected / Deleted / SketchLeft**: `ask_check`, at the start and end of `handle_event` and at the end of `sketch_pick`.
  - **Undone**: undo and redo in `picks.rs`.
  - **AnotherAsk**: `open_ask`.
- A refused value is the only case where the ask stays.
- A click, Fit or tree row that takes no text leaves the ask open while its dimension stays selected. This keeps N-373's tests.
- Each reason is reached through the window. The ends table reads the `ask::ENDS` record and requires exactly `[reason]` after each end's inputs.
- The table uses `AskEnd` itself, with exhaustive matches, so a new reason does not compile until the table has it.

**Size's text (law B).**
- `ask_exit` gives one text. Typing in Size shows in Value as you type; typing in Value or on the canvas shows in Size. Size taking the focus shows Value's text, selected.
- Return, Tab or Escape in either field takes it. Leaving both fields is the blur exit. The bar's own Size handling skips that batch (`ask_size_batch`).
- What a person sees: the same number in both fields while a dimension asks. After any end, Size is empty and Properties shows the stored value. After a refusal, both keep the typed text.
- On the worker path, Value keeps the submitted text until the answer, then shows the stored value. Putting the old value back early was re-taken as typed when the close request replayed.

**The four sentences (law C).**
- `whole_label` writes the stored number into the ask, the receipt ("reached"), "kept at" and "stays". The drawn label keeps three decimals; `show_number` is untouched.
- Deviation: I used `fields::full_number`, not `field_number`. On this main `field_number` rounds to six decimals, so 1e-9 would read "0" and 12.3456789 would read 12.345679. `full_number` is what the Value field shows.
- Hand-written literals pass for 0.000000001 and 12.3456789 in all four sentences, for example "Length 1 kept at 12.3456789 mm."

**Law 5, by target.** Each with 14 typed, on both paths.
- **Empty space**: "Length 1 = 14 mm. …", then nothing selected.
- **Another curve, Dimension in hand (one-click placement)**: "Length 1 = 14 mm. Diameter 2 = 24 mm. Type its value … keep 24."
  - A line needs two clicks. The first click says the receipt and the tool's prompt; the second click's ask comes without the receipt (window bn1).
- **Label, one click**: "Length 1 = 14 mm. <state>. Diameter 1 = 20 mm", with that label selected.
  - Before the fix, the blur redrew the labels between press and release and the click said "No outline selected". The view now keeps the label the press landed on (`crates/viewport/src/view/drag.rs`).
- **Label, two clicks**: "Length 1 = 14 mm. Diameter 1 = 20 mm. Type its value … keep 20."
- **Toolbar button (Fit)**: "Length 1 = 14 mm. …"; no ask.
- **Tree row**: receipt first, then the row's selection.

**Table size and red count on the code before the repair** (`f664133c`):
- **Table of placements**: 21 makers × 6 states (now including the worker's state) × 15 keys = 1,890. 1,695 are made; the 13 maker-state pairs that cannot happen are not made. 315 red. Mostly law A's digit-and-Save after the end (206 lines) and the rounded angle in the ask (120 lines).
- **`ask_ends` tables**:
  - ends (2 paths × 10 reasons × 2 fields): 40 cells, 14 red
  - clicks (2 × 6 targets × 2): 24 cells, 22 red
  - numbers (4 sentences × 2): 8 cells, 8 red
- **Reviewer's sequences**: 6 named tests, all 6 red on content (for example finding 2 saved 9, finding 3 saved 3 and 9, law 5 "No outline selected").
- **Worker path**: the line is `dimension_edit::large`, curves or constraints ≥ 64. The harness counts inputs that held a pending worker edit (`Win::worker_seen`), and every cell that takes text asserts worker_seen > 0 exactly when its state is the worker's.
- **Unmade**: the reference and worker states where a maker cannot be in them.

**Take-outs.** Each piece taken out alone, the tables run, the tree restored. All seven fail on content:
- A, worker path: `review_bn_2` saved 9. Worker Answered: "Save wrote 4, not 14".
- A, after Save: `review_bn_3_save` saved 3. Four TakenBySave cells wrote 4.
- Ask found again by selection (Deselected taken out): four cells, "Save wrote 4, not 10". Run at `ab96d832`, after adding the step that selects the dimension again.
- B: `review_bn_1` red. 12 of 24 click cells "Length 1 is 10, not the typed 14"; 8 end cells red.
- C: 8 of 8 numbers cells read "0 mm" or "12.346".
- Law 5 receipt before the next ask: 8 click cells and both law-5 sequences red.
- Click on a label: "No outline selected" in 8 click cells and the label sequence. The viewport test is also red.

**Hidden windows.** Each saved, the file read, ended with `quit` and seen gone.
- **Finding 1**: Size 12 shows in Value. The click on Line 2 says "Length 1 = 12 mm. … Dimension: click another line…". Length 2 is placed with Size empty; Return in Size keeps 20. File [12, 20].
- **Finding 2**: on 70 curves, Return and Tab each answer "Length 1 = 14 mm"; a 9 on the canvas changes nothing. File 14 each time.
  - My first try had 63 curves, below the worker's line, so it does not count.
- **Finding 3a**: Save says "Length 1 = 12 mm. … Saved"; 3 on the canvas changes nothing. File 12.
- **Finding 3b**: 24, Pick, empty space, one click on the label gives "Diameter 1 = 24 mm" with no ask; 9 changes nothing. File 24.
- **Law 5 curve**: "Length 1 = 12 mm. Diameter 1 = 20 mm. Type its value …". File [12, 20].
- **Law 5 label**: a double click asks. 27, then one click on Diameter 2's label gives "Diameter 1 = 27 mm. … Diameter 2 = 24 mm", Diameter 2 selected; 9 does nothing. File [27, 24].
- My first label clicks landed on Properties rows; they were redone on the canvas at the drawn labels' places.

**Coordinator's item: savehand.**
- Only two cells differ, lines 252 and 257 of `app/src/visit/tests/savehand/cells.txt`. I compared the whole printed list with a temporary non-fatal compare, since reverted.
- `Field("bad-dimension")` and `Toolbar("bad-dimension")`:
  - old: `"-" is not a number. Sketch 3 has 2 degrees of freedom left. Point 1 can still move. Kept 6. Saved <file>`
  - new: `Diameter 1 stays 6 mm. "-" is not a number. Sketch 3 has 2 degrees of freedom left. Point 1 can still move. Kept 6. Saved <file>`
  - The law is N-357's law 3 sentence. Only those two lines were changed.
- Both sentences are there by construction. `apply_field` gives law 3's sentence for every refused dimension value. savehand's own law (`law.rs:91`) requires "Kept 6. Saved <file>" for every refused field at Save.
- I tried dropping "Kept" when a dimension's answer already says it stays. `law.rs:91` failed, so I put it back. The number in "stays" is the field's.
- Other records under `app/src` that a sentence of mine could reach: `visit/tests/savehand/first_save.txt`, `refresh/tests/approx1/cells.txt`, `tests/toolbar_wrap/main_1320.txt`. None holds "stays", "Kept", "kept at", "Type its value" or a dimension label.

**Demos.** Not changed this round: `git diff 141d49ad -- demos` is empty.

**Changelog.**
- The piece describes laws A, B, C and 5 as built.
- "Still open" lists N-393's four items: text pending in Size with no ask open; a refused zero on the worker put back as 10; an ordinary receipt's three decimals; "Dimension added (reference)" for a reference made by picks.
- It also says a diameter across a centreline is made with the tool, its label placed across the line (N-391).

**Runs at the final head `bbd29610`.** All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release.

| Run | Command | Result | Time |
| --- | --- | --- | --- |
| Build | `cargo build --release --offline -p solid` | ok | 5.80 s |
| Guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 passed, 0 failed, 0 ignored | 48.88 s |
| Modules | `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::` | 501 passed, 0 failed, 0 ignored | 1572.36 s |
| Visit | `cargo test --release --offline -p solid -- visit::` | 29 passed, 0 failed, 0 ignored | 689.56 s |
| Demos | `tools/gate/demos.sh` | 34 passed, 0 did not | 20:52:31 to 21:09:17 |
| Viewport | `cargo test --release --offline -p solid-viewport`, at `c9fbedb6`; viewport unchanged since | 141 passed, 0 failed | 0.90 s |

- The previous round of these runs, at `ab96d832`, had the guards red: `tests::sources::every_caller_of_commit_fields_stops_on_refused`, because `ask_take` dropped the answer. Fixed in `bbd29610`, and every run above was repeated after it.
- Logs: `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/round2/final-runs-2.log`.
- Take-out script and logs: `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/round2/takeouts2.py` and `takeout2-*.log` beside it.
- Window script: `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/round2/hw2.py`.

**Not run.** The app's whole crate and the volumes (not mine). The main table under each take-out: the take-outs ran the `ask_ends` tables and the six sequences, not the 1,695-cell table.

**State.** The tree is clean. Every hidden window ended with `quit` and was seen gone (pgrep empty). Nothing of mine is running.
