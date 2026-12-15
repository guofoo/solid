# dimvalue1, stage 2: stopped at the demos (hand-back of the Opus engineer), 2026-12-15, 13:42

Kept as it came. Ruled in decision N-381.

---

dimvalue1, stage 2: stopped at the demos, as the brief says. The table is built and red on main. The laws are not built.

**Why I stopped.** Law 1, as ruled, replaces the bar's "Dimension added. …" with "Length 1 = 10 mm. Type its value and press Return, or Escape to keep 10." and then the freedoms. That happens at every placement of a driving dimension: by the tool, by picks and then the command, and by a double click on a label. Six demos check that old sentence right after a placement, so their steps meet an ask they do not expect. I found these by reading the scripts against the ruled sentence. I did not build the laws and run the demos to see them fail.

The brief says "stop and say which step; do not edit the demo", so I stopped. Nothing under `demos/` is changed.

**The steps that meet the ask**

- **demos/v0.5.sh, step "2 dimension it 60 by 40 and fix a corner"** (picks, then `press Dimension`):
  - line 466: `expect_status "Dimension added. Sketch 1 has 1 degree of freedom left. Point 3 can still move"`
  - line 472: `"Dimension added. Sketch 1 is fully constrained"`
  - step 3 at lines 502 and 507: the same two sentences for Point 6.
  - `expect` in v0.5 is an exact string compare (`[ "$got" = "$want" ]`, line 215), so the first failure is line 466.
- **demos/v0.8.sh**, lines 531, 537, 543, 550, 555 and 560. Picks then Dimension: Length 1, Distance Point 1 to Line 2, Radius 3, Distance 1, and two more distances, each with an exact `"Dimension added. Sketch 1 has N degrees…"`.
- **demos/v0.10.sh**, line 537: `"Dimension added. Sketch 2 is fully constrained"` (picks then Dimension on Line 2).
- **demos/v0.12.sh**:
  - lines 344 and 348: `expect_status "Dimension added"` after picks then Dimension.
  - line 368: the same, in its `dimension()` helper, used for the eight driving dimensions.
  - line 356 double-clicks a label, which would also open an ask. That step only checks the label's text, so it is not a failure.
- **demos/v0.30.sh**:
  - line 182: `w.expect('Dimension added')`, in `dimension()`, which is used at lines 199–288. This `expect` is a substring search of the whole UI tree, and nothing else in the tree says those words.
  - lines 372 and 376: `'Added Distance Point'` and `'Added Distance Origin'`. These are tool-route distances to part edges in a sketch on a face. The ask's sentence begins "Distance Point …", so neither string is in the tree any more.
- **demos/v0.31.sh**, line 179: `w.expect('Dimension added')`, in `dimension()`.

The demos' later steps after a placement would get through an open ask: a click elsewhere with nothing typed, one Escape before Finish Sketch (v0.30, line 377), and a tool press, which clears the selection. The failures are only the sentence checks.

**What you could rule** (your call, not mine)

- (a) These steps change to the ask's sentence, because what they check has changed (N-370's rule).
- (b) The ask's words go in the bar's hint or readout, and the answer stays "Dimension added. …". That changes the ruled text of law 1.
- (c) Law 1's sentence keeps "Dimension added" at its head. Even then, v0.5, v0.8 and v0.10 compare whole strings and still fail.

As far as I can see, no reading of law 1 leaves all six unchanged unless the words leave the answer, as in (b).

**What is done**

- **Head:** `02b17231` on `dimvalue1`, on main `a16599aa`. It is one commit: "dimvalue1: the table of N-357's eight laws, red first on main".
- **Files:** `app/src/dimensions/ask_table.rs` (new, the table) and two lines in `app/src/dimensions.rs` (`#[cfg(test)] mod ask_table;`). No other file changed: no model, engine, kernel, demo, notes or gate code.
- **The table's lists:**
  - **Kinds:** 8, the relations that carry a value. `kind_of` matches every `Constraint` variant with no catch-all.
  - **Routes:** 2, the tool and picks then the command.
  - **Makers:** 21.
    - 8 shapes: Line→Length, Points→Distance, PointLine→DistanceToLine, Gap→DistanceToLine with Parallel (law 8), AcrossCentreline→DiameterToLine, Arc→Radius, Lines→Angle, Circle→Diameter.
    - Each shape by both routes, plus an axis and a part edge by both routes, plus a double click on a label.
    - DistanceToRound is not made, with its reason in the table: the table's part has no round edge.
  - **States:** 5, namely free, last freedom, one too many, reference and unreachable.
  - **Keys:** 15:
    - none, Digits, Digits+Return, Return, Tab, Escape;
    - a click on empty space, a click on the next line, the Size field's Return;
    - Escape twice, Save typed, Save untyped;
    - digits before the frame, a number in Size after digits, a click with text typed.
- **Size:** 21 × 5 × 15 = 1,575 cells. 1,380 are made. Not made, each with its reason:
  - one too many by the double click;
  - a reference with the part edge;
  - a reference for the five shapes the guide part has no edges for, by both routes.
  - The size test asserts each count.
- **How it enters:**
  - It uses the window's own `handle_event` with real KeyDown, TextInput and KeyUp events, focus moves through the platform's cycle, and a draw.
  - It goes through the view's pick path: a MouseDown to the viewport, then `sketch_pick`, as the gate's tests do.
  - It presses buttons by their Clicked action, with the field's blur in the same batch.
  - Save goes through Cmd+S and waits for the file.
- **What it asserts:** the saved value (from the file for the Save keys), the selection, the key focus (Value, view or Size), the bar's sentence, the drawn label (`tests_drawn_label`) and the Size field.
- **Red count on main: 981 of 1,380 cells.** Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- dimensions::ask_table::`. Run 13:36:33 to 13:38:16. Result: 2 passed (the size test and a one-cell smoke test), 21 failed (one per maker), 0 ignored, finished in 92.21 s (real 102.96 s).
  - Every cell of free, last freedom and unreachable is red: 3 states × 15 keys × 21 makers = 945. This is mostly law 1: no ask sentence; and by picks and the double click, Value does not get the focus.
  - Reference is red for Digits, Digits+Return, Return and digits before the frame on its 9 makers: 36. Nothing says the dimension measures the part.
  - One too many and the other reference keys are green, as they should be, since those stay "as now".
  - Examples of true reds on main:
    - picks then Dimension leaves the focus on the view and drops the digits;
    - the Size field's Return says "Click the first point before entering a size";
    - one Escape puts the tool down ("Dimension cancelled");
    - an unreachable value says only the conflict, with focus on the view and Value back at 10;
    - a click with text typed says only the click's own words;
    - Tab moves the focus to another widget.
- **Two setup faults fixed before that count** (from the first run, 13:33:31 to 13:34:47):
  - The first harness used to make an unreachable dimension sat the point on an extreme of its circle. The solver read the new dimension as redundant there (`circle_extrema_imply`). It is now turned 30°.
  - A gap takes two freedoms with its Parallel, not one.
- **Logs:** `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/table-main-2.log` (counted) and `table-main-1.log` (before the setup fixes).

**Ready for when you rule (not in the tree)**

- A draft of the ask module is at `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/ask.rs`. It holds:
  - the `Ask` state;
  - `open_ask`, which law 1's three placements call;
  - `ask_answered`, called after `commit_fields` (law 3);
  - `ask_kept` (law 4);
  - `ask_take` through `commit_fields`, for Tab and the Size field;
  - `ask_window_event`, for Tab, Escape, digits and the reference's words;
  - the dimension's holds and stays words, through `fields::stays`.
- The design goes in by the existing doors only (edit_gate.rs unchanged):
  - placements are behind `refuse_view_input`;
  - Return and Tab go through `commit_fields`, then `refuse_field`;
  - Save goes through `refuse_field_in_hand` and `enter_save_field`;
  - law 2's held keys go to the queue at the top of `hold_window_event`, with a sentence of their own;
  - one new `commit_fields` caller (`ask_take`) needs its CALLERS row.
- None of this is built or run, so I claim nothing for the laws, take-outs, gate orders, hidden windows or pictures.

**Not run:** none of the laws' runs. That covers:
- the take-outs and the gate-order test;
- `dimensions::`, `dimension_edit::`, `fields::`, `sketch_ui::`, `sketch_tools::` and `edit_gate::`;
- the bar's tables and the source guards;
- `tools/gate/demos.sh`;
- the hidden windows: no app was started in stage 2;
- the changelog piece.

The table is the only thing that ran.

**State:** the worktree is clean (`git status` empty after the commit), the commit is on `dimvalue1` only, nothing is pushed, and main is not touched. Both background cargo runs finished. `pgrep` shows no `solid` from trialC, and no hidden window of mine was opened in this stage. Nothing of mine is running.
