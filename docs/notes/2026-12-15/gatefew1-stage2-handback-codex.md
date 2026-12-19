# gatefew1 stage 2 (Edit Sketch opens on a checked answer; input belongs to the mode on screen): hand-back of the Codex engineer, 2026-12-15, 19:59

The engineer's last message, kept as it came. Its records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/`; `runs.tsv` and `windows.tsv` are copied to
`gatefew1-stage2-evidence/`. Ruled in decision N-399.

---

## gatefew1 stage 2 · Edit Sketch opens on a checked answer

**Tested head `f973df17b5ccc49e3bf050f1b38f6208d3ebb2b2` on `gatefew1`.** All 126 applicable entry cases, 24 hidden-window saves and 34 unchanged demos passed. Laws 1 and 2 are built. Undo and Redo inside the editor still un-check support and the gate still refuses changes there.

I fast-forwarded to `305b8d45` for N-382. Local commits were `fa26a3fe` red table, `65da756f` checked entry, `a205688a` and `8b219ccd` merges, `d7801b39` held-input receipts and exit tests, `ef0e57c4` saved dimension kinds and `f973df17` final merge. I merged `main` through `3b2eab09` immediately before the final runs. It advanced during testing to `fc4fb175`. The results below apply to the stated head. Nothing pushed.

### What holds the laws

1. **Open once for the selected sketch.** In `app/src/editor_entry.rs`, all six routes resolve through `Entry::target` and use `App::request_editor`. It records document identity, revision, sketch and tool. A repeat shares the request. `projection_target` lets the part request the needed edges. The existing worker acceptance path filters generations. `settle_entry` exhaustively matches `entry_answer`. Free opens immediately at a safe boundary, Waiting stays in the part through previews and possible recovery, Solved uses checked edges, Lost keeps the existing repair guidance, Rolled or no answer coming stays in the part. A failed face attachment keeps its existing error. Recovery can conservatively wait on another root. Private `State::make_editor(Checked, …)` is the only maker. New sketches use Fresh. The source guard names the single test-only bypass `State::enter_editor`.
2. **Input belongs to the visible mode.** `visit/notice.rs::input_scope` calls `settle_entry` after outer dispatch. `main.rs` observes presses before input can be held. Entry waits through buttons, touches, keys, capture, release actions, queued or held input, text focus or draft, menus, dialogs and file work. `entry_ended` checks document, revision, selection and tool. Escape cancels. The viewport clears tap and double-press memory across the change. Part and open-path receipts survive before the opening cue. No new deferred queue or change to `deferred_input.rs`.

### Evidence

`app/src/editor_entry/tests.rs` crosses the six routes below with Free, Waiting, Solved, Lost and Rolled, and ten orders — before, during a press, after, preview alone, stale answer, failure then recovery, selection change, file replacement, Escape and Edit twice. **300 enumerated, 126 exercised, 108 red on the starting main, zero red now.** Both sizes are asserted. Per route Free and Rolled use Before, Solved and Lost use nine orders each, Waiting uses failed Fillet recovery. The other 174 combinations are excluded. The original failures were 102 early openings and six rolled entries. The corrected red run took 43 s, a private replay 273 s, each 0 passed, 1 failed, 0 ignored.

The windowless widget tree dispatches events and releases real worker replies in order. It supplies the name button’s second-tap marker, uses controlled picks and projection, and replaces the document directly. Real double clicks ran separately in hidden windows. Solved cases checked the first 100 mm reference and Point 2 at 22.5 mm. Re-read save snapshots contained the new distance of 22.5 mm or diameter of 75 mm across the line at −15 mm. Releasing Line 5 kept 22.5 mm and removed the link. The rebuilt Extrude measured 100 × 12 × 3 = 3,600 mm³. That volume assertion excludes Hole.

**No gate row dropped.** Opened, Upstream and Rolled can no longer put an unchecked editor on screen. `closed_fixture` asserts the part and its wait or Roll Forward first, then recreates the former state for the original refusal probes. The 258-cell gate and 16 field doors passed. Changes through shared setup affected 19 existing tests, 11 gate and eight exit tests. Twelve tests were added including the guard. No assertion coverage was removed. Held trials still send all presses. Synchronous controls now apply row and Undo to the part and omit commands with no sketch target. They compare receipts in order, selection, editor, history, snapshot, saved bytes and view behavior.

**Independent take-outs** used a private archive of `d7801b39` with its own target. Each ran `cargo test --release --offline -p solid --bin solid -- <filter> --nocapture` and failed on content, 0/1/0 each. Only test strengthening and the documentation merge followed.

| Filter | Failure with one change | Seconds |
|---|---|---:|
| `only_checked_entry_makes_an_editor` | Second maker counted twice | 258 |
| `the_button_and_its_release_belong_to_the_part` | Entered under button | 14 |
| `the_part_gets_a_queued_click_before_a_ready_answer` | Queued part click would reach sketch | 11 |
| `a_new_selection_ends_entry` | Still checking Sketch 3 after selecting Sketch 1 | 9 |
| `held_exits::at_the_work_bound` | Lost earlier receipts | 24 |
| `the_first_sketch_click_is_a_first_click` | Carried one tap into editor | 17 |

### Hidden windows

Each cell gives **waiting UI reads / app CPU centiseconds** from starting the route through first Finish Sketch, including selection, polling and frame capture. One observation per cell. Every first read showed the part, the sketch name and Escape cue. Each opening showed the sketch toolbar.

| Route | Small file | Small changed | Stair file | Stair changed |
|---|---:|---:|---:|---:|
| Toolbar | 59/67 | 40/32 | 3399/3213 | 2508/2786 |
| Row double click | 58/66 | 24/31 | 3430/4098 | 2009/2798 |
| Name double click | 55/65 | 13/27 | 4003/4462 | 2821/2778 |
| Sketch menu | 24/64 | 20/32 | 3854/3589 | 2401/2573 |
| Feature menu | 46/67 | 31/31 | 8501/4583 | 4618/2297 |
| Hole Edit points | 51/78 | 42/34 | 2721/2972 | 1241/1518 |

I released the reference, finished, saved and parsed each file, undid the edit and changed Extrude 1 for the second pass. The small part, including a Hole variant, saved Point 2 x = 22.5 mm both at 20 and 22 mm, Link 5 gone. The stair at 300 and 302 mm saved Sketch 4 Point 1 y = 150 and 151 mm, relation 5 gone. Hole saved Sketch 3 Point 2 x = 125 and 126 mm, distance 1 gone.

On both parts Escape and selecting Sketch 1 cancelled. Repeat Edit, Fit and Save worked while waiting. I held A and an uncaptured mouse press outside the widgets through the settled tree, sent text `37` before and `4` after, then released A. The part remained visible until mouse-up. Pick opened with empty size and the first release saved 22.5 and 150 mm respectively. The held intervals to tree settlement used 27 and 3992 CPU centiseconds. Captured presses can defer worker delivery. The dispatch test separately proved finalization under a press.

[Small wait](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/windows/final-guide-toolbar/file-first.png) · [Small open](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/windows/final-guide-toolbar/file-open.png) · [Stair wait](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/windows/final-stair-toolbar/file-first.png) · [Stair open](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/windows/final-stair-toolbar/file-open.png)

### Bar and lifetime

- “Checking support edges for {name}. Esc cancels” stays alongside part receipts until safe opening, cancellation or Roll Forward. Names over 36 characters keep the first 25 and last 10 around an ellipsis. `refresh::show_status_keeping` includes it in the fitted receipt.
- Escape gives “Edit Sketch cancelled”. The four other endings give “Edit Sketch cancelled. The selection changed”, “Edit Sketch cancelled. The part was edited”, “Edit Sketch cancelled. The document changed” or “Edit Sketch cancelled. Another tool is active”. The next ordinary receipt replaces them.
- “Roll forward to change {name}: its support edges are checked when it is built” or “Roll forward to edit this sketch” ends the request. Roll Forward and ask again. Invalid selection gives “Select a sketch in the tree to edit it”. The next receipt replaces these.
- Opening gives “Pick: click an outline to edit it” or “Point: click to place a point. Each point is a hole position. Finish Sketch drills them”. A lost curve retains the failure and available repair order, here “Click the lost curve, then press Delete to remove it”. Points keeps its Point cue. The next tool or action updates the bar.

### Final runs

Both thread caps were 4. Test rows use `cargo test --release --offline -p solid` followed by the shown arguments unless a full command is given. Seconds are from `date`.

| Command or arguments | Passed/failed/ignored | Seconds |
|---|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 11 |
| `--bin solid -- editor_entry:: --nocapture` | 11/0/0 | 112 |
| `--bin solid -- edit_gate:: --nocapture` | 21/0/0 | 889 |
| `-- sketch_ui:: sketch_tools:: sketch_copies:: features:: refresh:: visit::` | 556/0/0 | 6714 |
| `-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::` | 32/0/0 | 178 |
| `-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 39/0/0 | 89 |
| `--bin solid -- part_sketch::follows_tests:: history::failed_marks:: finish::hole_points::` | 9/0/0 | 31 |
| `cargo test --release --offline -p solid-viewport` | 140/0/0 | 5 |
| `tools/gate/demos.sh "$demo"` for each demo, stop on failure | 34/0/0 | 933 |

**Demo diff empty.** Earlier runs exposed seven exit failures on `a205688a` (549/7/0, 6877 s), then a held-view receipt order failure. I corrected the dispatch boundary in the fixtures, preserved receipts and checked the new input order. Earlier compilation, fixture, stale-generation, dimension-selection and window targeting failures are recorded in [stage2](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2), with `runs.tsv`, `windows.tsv`, `pids.tsv`, outputs and take-out diffs.

The v0.34.6 changelog lists the remaining inside refusals and the lack of Retry if a worker dies. Escape cancels. I did not force worker death, use native file panels, run the whole app crate, or run model, engine or volumes. This branch changed neither model nor engine. All **39** manually started hidden windows, including 14 final windows, ended with remote `quit` and were confirmed gone by `pgrep`. The demo gate managed its own windows. `git diff --check` passed, `git status --short` was empty and nothing of mine is running.
