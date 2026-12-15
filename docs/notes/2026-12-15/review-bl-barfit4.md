# Review BL of `barfit4`: the report (a fresh Opus reviewer; 2026-12-15 02:53 to about 06:40)

The reviewer's last message, as received (it could not write a report file; this is the
only copy). On branch `barfit4` at `851db123` in `.worktrees/new/port1`.

Clean by N-101

Review BL of `barfit4` at `851db123` (the engineer's `3ea1d393` with `main` merged in, which brought in `rectsize1`). Done in `.worktrees/new/port1` and in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBL/`, 2026-12-15 from 02:53 to 06:45. I wrote none of the code. The harness refused to let me write `report.md`, so this message is the only copy of the report.

**Verdict.** I found no false sentence that this branch makes, no lost work and no wrong number. I found one false direction (finding 1, a part that is hidden), but `main` gives the same wrong direction in the same state, so by N-322 it is listed and not held against the branch. Every replay of a known fault now reads true. Each of the nine repairs fails its table on content when taken out. The app's whole crate passes with `rectsize1` merged in, and so do the guards, the volumes and all 34 demos.

**How I read the words.** Every status, hint, readout and panel text quoted below was read whole from the `json=1` form (`solid-remote <pid> ui find role=static_text json=1`, each node's `text` field), never from the compact tree. After typing over a field, my driver read the field's whole value back from the `json=1` form and asserted it before Return (`rv.py`, `type_field`). All windows were hidden: `MAKEPAD_HIDE_WINDOWS=1 --remote <copy>`, with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Tree rows were clicked with a real pointer click at the row (`mouse k=click`). Toolbar buttons were pressed through accessibility.

## 1. Replays of the known faults (hidden windows of this build)

**Law A, the closing sentence:**

- **Count 6** (P3, Count typed 3 to 6 with Return, 760): "Count 6. The rest is in Properties". All five left-out sentences are in Properties' note. At 1000 and 1320 the whole notice fits.
- **Mixed document** (P6U, 760):
  - Open: "Opened case.solid. There is more: select a marked row in the tree to read it".
  - Pattern selected: "Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree".
  - Union 1 selected: "Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it".
  - Fit with Union 1 selected: "Fit to view. The rest is in Properties and at the other marked rows in the tree". True: Union 1's notice is in its panel and the pattern's row is marked.
- **Reversed bracket**, at 760, 1000 and 1320; open, and for each of its 5 marked rows: select, Fit, select again.
  - Marks: Hole 1 (4 of 4 cut), Sketch 4 (ends elsewhere), Fillet 1 (ends elsewhere), Union 1 (notice), Mirror 1 (notice).
  - Fit with Fillet 1 selected at 760: "Fit to view. Union 1: The bodies do not touch. Mirror 1: The repeated feature leaves pieces that do not touch. The rest is in Properties and at the other marked rows in the tree". What is left out is Sketch 4's notice and "1 more row has a notice", and that row is Fillet 1. Fillet 1's notice is in its panel. True.
  - Union 1 and Mirror 1 now carry "(notice)". In the measurement they were the reversed bracket's unmarked rows.
- **Other documents:** P12 and P50 (select, Fit, select again at all three widths), P6FC and m3. Each "The rest is in Properties" holds:
  - P12 and P50 say "Selected Linear Pattern 1. The rest is in Properties".
  - On P50 the whole 48-copy notice (to "Copy 50 lands off the part") is in the panel's `selection_note`, which is scrolled.
  - On m3, Sketch 3 says "The rest is in Properties" at 760.
- **Unmarked document:**
  - The long Union row now shows its name ellipsized and "(notice)" at x 169 to 221, inside the 230-point tree (checked on the frame).
  - Exit from a new 6-circle sketch by clicking Box 1, at 760, 1000 and 1320: "Sketch 1: 6 closed outlines. Extrude makes a body from it. Selected Box 1. Union of the outboard bracket and spacer plate on the left end of the transverse drive shaft: The bodies do not touch". It is whole, so there is no closing, and the readout is there.

**Law B, the readout:**

- **By-hand case 1** (P3, 760, 6 circles and a path, Escape, Finish).
  - Status: "Sketch 3: 6 closed outlines and 1 path. Extrude makes a body from it. Linear Pattern 1: 2 of 3 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane".
  - Readout, after everything settled: "An under-constrained sketch can still be extruded. Sketch 3 has 24 degrees of freedom left. Circle 1 can still change radius".
- **By-hand case 2** (byhand6, 1320): the same, with "Sketch 6 has 7 degrees of freedom left", and it survives the pattern's health.
- **P6 at 1000:** the readout is "An…" beside a 3-line status. N-330 gives the status first claim, so this is allowed.
- **Exit by a click on Box 1** (none.solid, 760, 1000 and 1320): "Sketch 1: 1 closed outline. Extrude makes a body from it. Selected Box 1", with the readout "An under-constrained sketch can still be extruded. Sketch 1 has 3 degrees of freedom left. Circle 1 can still change radius".

**The face's answer** (face3, Finish of Sketch 6 on a face):

- At 760, 1000 and 1320: "Sketch 6: 1 closed outline. Extrude makes a separate body. Shift-click a body first to add or cut. Fillet 2 failed. … Showing Box 2. Fillet 3 failed. … Showing Box 3. Fillet 4 failed. … Showing Box 4". All three failures stay. The readout is "An…" at 760 and whole at 1000 and 1320.
- Exit by Box 1 at 760: "… Shift-click a body first to add or cut. Selected Box 1. Fillet 2 failed. … Fillet 3 failed. … Showing Box 3. There is more: select a marked row in the tree to read it". Box 1 has no mark, so this is the generic closing. Fillet 4 is marked (failed). The readout is "An under-constrained…".

**Law C, the receipts** (1320, then the same at 760):

- lug Fillet, tool first: "Created Fillet 2, which runs on round the edges tangent to the pick: 7 edges, 141.115 mm in all". One line at 760.
- lug Fillet, selection first: the same receipt.
- lug Chamfer: "Created Chamfer 1, which runs on round the edges tangent to the pick: 7 edges, 141.115 mm in all".
- branch Fillet and Chamfer: the first receipt is "Created Fillet 1, which runs on … 4 edges, 122.832 mm in all", then "Created Fillet 1. The run round the edges tangent to the pick is not known on an approximate body". Chamfer reads the same.
- stack Chamfer at 760: "Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body. Fillet 2 failed. … Fillet 3 failed. … Fillet 4 failed. … Showing Box 4". All three are kept on 3 lines. The stack Fillet 5 reads the same.
- Undo and Redo: "Undo creation of Fillet 2. Nothing selected" and "Redo creation of Fillet 2. Selected Fillet 2". N-355 keeps this Redo form.
- No receipt names its feature twice. The count and the millimetres are kept, and the panel keeps its old words.

## 2. Each repair taken out alone

Each cut was applied with `git apply`, its filter run with `--nocapture`, then reversed with `git apply -R`, and the tree was seen clean before the next one. Patches are in `cuts/`, outputs in `cut-*.txt`, and the log in `cuts.log`.

| Repair taken out | My cut | What failed (content) | Engineer's count |
|---|---|---|---|
| 1. The marks | `notice = false` in `combine/tree.rs` | 18 configurations, "apart/1: Union 1 unmarked" through split cut/3, and Mirror 1 under repeat and loose repeat | 18 |
| 2. The owner-aware closing | `shown` forced to None in `show_edit_status` (narrower than the engineer's) | 145 faults, for example `copies/1 Selected(7) 760: "Selected Linear Pattern 1. There is more: select a marked row in the tree to read it", expected "Selected Linear Pattern 1. The rest is in Properties"` | 225 (theirs also removed the picker closing) |
| 3. The prompt's separation | the `row.prompt = Some(prompt)` line removed | 126 faults, "expected a separate notice "2 of 6 holes cut. Copy 3 …" before the tool prompt, got "Picked: Linear Pattern 1. 2 of 6 holes cut. …"" | 126 |
| 4. The readout's lifetime | `self.sketch_readout = None` back in `show_status_keeping` | 216 of 240 at each width (648); readout rect 0x0 under "… Union 1: The bodies do not touch. The section and geometry worker panicked" | 648 |
| 5. The row exit | first, `finish_answer` removed from `pick_item` | the first row cell failed on content ("Sketch 1: … Selected Box 1", readout 0x0), then the test hit `expect("a real face query")`. That cut was too broad, so I made a second | |
| 5b. The row exit | early return in `finish_answer` unless the answer is the summary | 120 of 240 at each width (360), all row=true cells, same content | 360 |
| 6. The face's amendment | the summary alone written after the face answer | 120 of 240 at each width (360), "FAIL under, row=false, nothing, [Health, Face], 1320 …: Sketch 1: 1 closed outline. Extrude makes a separate body. Shift-click a body first to add or cut" (the health is gone). The selected-Fillet test also fails on its assert | 360 plus Fillet |
| 7. The end at the next input | `if pressed { end_sketch_answer }` removed | 240 of 240 at each width (720), "next key: Sketch 1: … Extrude makes a separate body …" (the face answer amended after J) | 720 |
| 8. The known run | the old `Created {name}. {reach.words}` | 5 tests and 20 cells, "the receipt is "Created Fillet 1. Fillet 1 runs on from it …", not "Created Fillet 1, which runs on …"" | 20 |
| 9. The revised run | `Created {0}. How far {0} runs on …` | 4 branch cells, plus the stack: "… Fillet 3 failed. … Showing Box 3. There is more: select a marked row in the tree to read it", where all three were expected | 4 plus stack |

The panics at `finish.rs:75` that appear in these outputs are the table's own stimulus ("test geometry worker stopped"), not failures.

## 3. The tables as I read them

- **Expected words.** In `bar_answers.rs` the closing sentences are written by hand. Owners are read independently, from row names at the start of each piece and from the clicked row, never from `joined()`. The prefix kept is recomputed by the test as the longest prefix that fits 3 lines, using the app's `bar_lines`. The receipt and the rows' words themselves come from the code's pieces. The tool prompt is written by hand.
  - `finish.rs` asserts the readout against `dimensions::state_note` with the hand-written prefix, and the health, report and face words against literal sentences.
  - In `reach_table.rs` the receipts are hand-written format strings, and the stack case is a literal 3-line sentence.
  - In `bar_fit.rs` the changed expectations are literal closings.
  - `bar_history` sets `picking: true` on synthetic pieces and still takes its expected words from `joined()`. It is a layout and history table, not a words table.
- **Where each cell enters.**
  - The list's `PortalListAction::ItemClicked`, with taps and shift.
  - Toolbar `ButtonAction::Clicked`.
  - `KeyDown` events.
  - A typed field's `Returned`, or `KeyFocusLost` in the same action batch as the exit.
  - Later answers released through the real answer gate, a real geometry worker made to stop, and the real face mailbox, held and released in 10 orders.
  - Finish entered while drawing: a chain ended by Escape.
  - This is where the window makes the state. The only thing upstream of the window is the widget action, which replaces the raw mouse event.
- **The lists that define the cells.**
  - A: 14 notice kinds (copies, split, ends, Fillet, Chamfer, lost, apart, ineffective, split cut, repeat, empty cut, full count, cut copies, loose repeat) × 1 to 3 marked rows × 3 widths × 8 panels (Nothing, Plain, Heading, Several, Pick, Operand, Selected, Fit).
  - B: under, full or mixed × toolbar or row exit × prior (nothing, receipt, one, three) × 10 arrival orders × 3 widths.
- **What of the class is not in them:**
  - a hidden part (finding 1);
  - Roll Back;
  - tools other than Fillet as Pick or Operand;
  - Measure;
  - a face or edge picked in the view;
  - more than one failure in a part ("One failure per part here");
  - the "N more rows/parts" counted pieces as owners;
  - long row names;
  - feature-press exits (listed open);
  - a late *failed* run.
- I covered Roll Back, the other tools, Measure and long names by hand (section 4). They were true.
- Code-keeping note, not a finding: the new tables `include_str!` documents from `docs/notes/2026-12-14/…/parts/` and `review-bj-evidence/`, so the test crate now depends on the notes folder.

## 4. One step to the side

**Law A: obeying the closing**

- Each tool in hand, on P6U at 760, with the closing read and Union 1 then clicked:
  - Fillet, Chamfer, Shell, Hole, Mirror, Linear Pattern, Circular Pattern, Sketch on Face, Sweep, Loft, Rib, Revolve and Extrude Cut all end with "There is more: leave the tool, then select a marked row in the tree to read it".
  - With those tools, a click on the row is taken as a pick ("Picked: Union 1. …") or ignored. Telling the person to leave the tool first is therefore true.
  - Following it with Fillet, Hole and Linear Pattern (Escape, then click Union 1): "Fillet cancelled. There is more: select a marked row in the tree to read it", then "Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it". The panel holds "The bodies do not touch.", and clicking the pattern shows "Copy 6 lands off" in the panel.
  - Measure ("Pick the first point to measure. There is more: select a marked row in the tree to read it"), Move, Rotate, Plane, Extrude (no sketch) and Union: a row click selects the row and Properties shows its notice. True.
- **Selections:**
  - Heading Part 2: "Selected Part 2. There is more: select a marked row in the tree to read it" (true).
  - Plain row Box 8: generic closing (true).
  - Two marked rows: "Selected 2 objects: Linear Pattern 1, Union 1. There is more: select a marked row in the tree to read it" (true).
  - Edit Sketch with Line: no closing ("Line: click the corners. Return closes the outline"), because the health is held back.
  - Exit from the sketch by clicking Union 1: "Sketch 2: 1 closed outline. Its feature uses this sketch. Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it" (true).
- **Roll Back** (reverse, Fillet 1 selected, then Roll Back, 760):
  - "Rolled back to before Fillet 1. Roll Forward shows the whole part. Union 1: The bodies do not touch. Mirror 1: The repeated feature leaves pieces that do not touch. There is more: select a marked row in the tree to read it".
  - Selecting Union 1, Mirror 1, Hole 1 or Sketch 4 gives the right "another marked row"; selecting rolled-back Fillet 1 gives the generic form. All true.

**Finding 1: a hidden part (listed; the same on `main` by the code, not held).** Steps:

1. Open P6U at 760.
2. Toggle Part 2's check box. The answer is "Hidden Part 2. There is more: select a marked row in the tree to read it". The whole message still includes "Union 1: The bodies do not touch", and Union 1 keeps its "(notice)" mark.
3. Click Union 1. The answer is "Hidden objects cannot be selected. There is more: select a marked row in the tree to read it", and Properties says "Nothing selected…".
4. Select Linear Pattern 1. The answer is "Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree". The other marked row is the hidden Union, which cannot be selected.

Doing what the words say does not show the Union's notice. On `main` the closing in this state is the same STATUS_MORE sentence, the Union row has no mark, and the click is refused the same way. I checked this by reading the code (`fit_status`, `joined`, the pick of a hidden row: unchanged by the branch). I did not run a `main` build. The engineer's hand-back admits it ("A hidden part can still need showing first"). The changelog does not list it under Still open; that is a record point. Code involved: `app/src/refresh.rs` (`closing`, `shown`) and `app/src/health.rs` (the health still names a hidden part's rows).

**The "(notice)" mark**

- **Undo and Redo** (P6U): Cylinder 1 Position X typed 150 to 0 makes the bodies touch. The mark goes ("Position X 0 mm. There is more: select a marked row in the tree to read it", with only the pattern left). Undo brings it back ("Undo edit to Cylinder 1. Selected Cylinder 1. …"). Redo takes it away again.
- **A long name:** the name gives way (ellipsized), and the mark stays visible inside the tree (unmarked.solid, frame checked).
- **The sweep:** 196 documents opened at 4000 × 2400. They were the 4 samples, the 3 demo fixtures, the 39 gate parts, the 57 measurement parts, and the by-hand 14, 15 and 16 parts. In 0 of them does a "Name: …" or "Name failed …" piece have an owner row with no mark.
  - Rows marked "(notice)": plate (Union 1), f9 (Cut 1, "The cut removes no material"), P6U, bareunion, reverse (Union 1, Mirror 1) and unmarked.
  - Every one of them is spoken in the health.
  - P50 and P52 are still cut at 4000; their pattern row is marked.
  - Counted "N more rows" pieces were not resolved to rows by the sweep.
- **Demos that find rows by name:** v0.6 and v0.23 pass, and so do all 34 demos.

**Law B: what ends the readout** (none.solid at 1000, a fresh Finish before each action)

- **Kept:** a hover over the view, a hover over the tree, a resize.
- **Ended:**
  - an orbit drag ("Orbited view");
  - the wheel ("Zoomed view");
  - J (the status is unchanged);
  - Shift alone (the status is unchanged);
  - Save ("Saved …/case.solid");
  - Undo ("Undo Circle. Selected Sketch 9");
  - the same sketch row clicked again ("Selected Sketch 1");
  - a click on empty Properties;
  - a click on the status bar itself.
- This is what Law B(1) asks: the person's next input. I note that a modifier pressed alone, or a click on the bar, also ends it.
- **Finish of each kind of sketch:**
  - fully constrained (plainfull): "Sketch 6 is fully constrained";
  - path only: "Sketch 1 has no closed outline to extrude", with the readout "Sketch 1 has 3 degrees of freedom left. Point 1 can still move" and no "can still be extruded";
  - empty: "Removed empty Sketch 1" and no readout (right);
  - mixed: "An under-constrained sketch can still be extruded. Sketch 6 has 7 degrees of freedom left. Circle 1 can still change radius";
  - on a face: as in section 1.
- **A face answer after the next input:** I tried 4 times to press J between Finish and the face answer, on face3 at 1320. Each time the answer had already arrived ("separate body", readout gone). It could not be made by hand. The table and the code (`end_sketch_answer` clears `pending_sketch_hint`) cover it.

**Law C**

- Nothing that the old receipt said was lost: the count, the millimetres, singular or plural.
- **A late failed run (not made).**
  - Fillet 40 and Chamfer 40 on the lug are refused before creation: "The face of Extrude 1 is 10 mm wide beside an edge this chamfer runs on to from the edge picked. A 40 mm chamfer needs 40 mm."
  - Chamfer 9.9 is created and then becomes approximate: "Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body".
  - I found no route to `FinishAnswer::Failed` after a run had been said.

**The merge with `rectsize1`**

- In the sketch editor (plainmixed, a rectangle drawn from the origin, Width typed 60 with Return), at 1000 and at 760 the bar reads, whole and on one line: "Width 60 mm. The centre moved to (30, 9.899059) mm. Held by Point on: Point 6, Line 1, Coincident: Point 4, Origin."
- The branch's pieces do not touch it: the health is held back while editing, so there are no rows to cut.
- **Observation (not this branch's; the same on `main` by the code).** Steps: type Width 70 without Return, then press Finish Sketch. The bar says "Sketch 6: 2 closed outlines and 1 path. Extrude makes a body from it" with the readout. The saved file shows that Width 70 *was* applied (points at x = 70), but its receipt ("The centre moved to …") is not said. `sketch_status` → `status` → `publish_answer` replaces the field's answer the same way before this branch.

## 5. Runs (four threads, offline; seconds from `date` or `time`)

| Command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | – | 16 (and 6 after the take-outs) |
| `cargo test --release --offline -p solid --no-fail-fast` (whole crate, with `rectsize1`) | 1379 | 0 | 4 | 11019 |
| tables: `-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::` | 32 | 0 | 0 | 232 |
| guards: `-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 61 |
| `tools/gate/volumes.sh` | 39 bodies, "all as recorded" | 0 | – | 156 |
| `tools/gate/demos.sh` | 34 | 0 | – | 946 |

- Whole-crate breakdown: the unit binary 1372 passed, 2 ignored (controller timing, bracket replacement timing). `sketch_latency`: 1 ignored. `sketch_parity`: 2 passed, 1 ignored. `step_exchange`: 5 passed. The engineer's 1,372 total was before `main` was merged in.
- The tables, guards, volumes and demos ran on the rebuilt clean binary, after the take-outs.
- Not run: the model's and the engine's crates. `git diff 851db123^2 851db123 -- crates vendor` is empty: the branch changes no file of theirs.

## Every probe I did not run

- A `main` build, so "same on `main`" for finding 1 and for the Width observation comes from reading the code.
- A face answer arriving after the next input, by hand (4 tries, all too slow; see section 4).
- A late failed run (not reachable in 3 tries).
- Exits from a sketch by a feature press (listed open by N-365).
- Sketch drills or a Hole fed by an edited sketch, after Finish.
- A face or an edge actually picked in the view (my click at 300,400 hit nothing).
- Every tool with the Operand form other than those listed above, and Edit Sketch with each sketch tool (only Line was tried).
- The "(notice)" kinds one by one in a window (ineffective union, empty cut, split cut, repeat that adds nothing): the table's mark take-out covers them; I saw only bodies apart, a cut that removes no material (f9) and a Mirror leaving pieces apart.
- Grouping of a hover with a worker report.
- VoiceOver accessibility actions.
- Undo and Redo after a run became approximate.
- The demo documents' rows at narrow widths (the sweep was at 4000 only).
- The `rectsize1` refusal sentences, and Corners typed with this bar.
- The real GPU judged by eye beyond the two frames I looked at: the tree with the long Union row, and the editor.

## Process notes (honest)

- Once I started `lawc.py` with `&` inside a Bash call, which is against the brief. It ran to its end and its 6 windows ended with `quit` and were seen gone.
- Once a redirect wrote `/tmp/x1`. I deleted it.

## End state

- `git status --short` in `.worktrees/new/port1` is empty, and HEAD is `851db123`. Nothing was committed.
- 267 hidden windows of mine were started. Every one was ended with `solid-remote <pid> quit` (266 with exit 0, plus probe0, pid 83238) and seen gone with `pgrep -x solid`. The ledger is `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBL/closed.txt`.
- No process of mine is running. I touched no window that I did not start, including the owner's (53890).

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBL/`: the outputs `lawa1.out`, `lawa2.out`, `lawb-*.out`, `lawc.out`, `tools1.out`, `sweep.jsonl`, `full.log`, `tables.log`, `guards.log`, `volumes.log`, `demos.log` and `cut-*.txt`; the patches in `cuts/`; my driver `rv.py`; and the per-window words in `windows/*/words.jsonl`.
