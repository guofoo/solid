# dimvalue1, round 3 (N-405): the Codex engineer's hand-back, 2026-12-15, 22:05 to 23:27

The engineer's last message, kept as it came (a fresh Codex engineer who took the branch at `bbd29610`, decision N-404). Its report and records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`.

---

# dimvalue1 round 3 hand-back

**Head `c71a3c8a099173ea66fd2cd01fc00170e643c0fa` on `dimvalue1` is ready for independent review.** I took over at `bbd29610` and sign for the branch. All requested final runs passed.

- `c920c8d6` added the tables and declared the closed lists without changing app behavior.
- `c086b824` corrected the expected empty-click sentence for Pick and reran the affected tables on the unrepaired code.
- `c71a3c8a` repaired the app and updated the changelog.

## What changed

**O.** `App::open_ask` in `app/src/dimensions/ask.rs` takes the draft still in Size, selects it in Value and leaves the stored number alone. The bar begins `Length 1 = 10 mm. Size has “18”. Press Return to use it, or Escape to keep 10.` The picks-first command now leaves Size available to this function. A reference leaves it untouched.

**R2.** `App::retry_ask` restores both fields and selects the refused draft in the sender after Properties refreshes. Return identifies Size from the action even when focus has moved. Tab uses the focused field. A canvas digit goes to Value. The worker carries the sender with the submission. An already handled Size action is excluded from replay so it cannot replace the refusal with a drawing instruction. Return and Tab keep the prompt on refusal. A click, Save or command still takes the text, reports refusal and proceeds.

**C2.** `fields::apply_field` calls `dimensions::ask::receipt` for a dimension edit, including a parse failure. Both paths produce the receipt before Save or a command adds its words. This also covers ordinary edits of a dimension’s Value. The Value row and prompt sentences use `ask::value_text`, with one call site for `fields::full_number`. I kept this base’s precision. The drawn label still rounds to three decimals. `App::end_ask` remains the single end.

**Tool change on main.** I built `351ff4d4` in a private archive. In a hidden window, Line showed 18 in Size. Selecting Dimension cleared Size immediately. Placement selected 10 in Value and Save wrote 10. I kept that behavior. Typing after taking Dimension is different because the draft is still there at placement.

## Tables and review findings

Red counts are cells on the app code of `bbd29610`. All these tables passed on the final head.

| Table | Made | Red before repair |
|---|---:|---:|
| Placements | 1,695 of 1,890 | 0 |
| End gestures | 80 | 0 |
| Click targets | 24 | 0 |
| Four sentences × two long numbers | 8 | 0 |
| BN’s named round-one replays | 6 | 0 |
| Openings and unchanged draft | 84 | 70 |
| Reference with standing Size | 2 | 1 |
| Opening × source × draft × submission × path | 456 of 576 | 240 |

- **Lists.** The `choices!` declaration in `ask.rs` generates each production enum and its own `ALL`. The tables iterate those lists. Exhaustive matches cover `AskEnd` in `end_ask`, `EditPath` in `start_dimension_edit`, `Source` in the field handling and `Click` in `click_receipt`. The six targets come from viewport, toolbar and tree dispatch. The cases use empty space, a curve, a label once and twice, Fit and the sketch row. The row must keep Length 1 selected. A new prompt gets the later 4 and the file must still hold 14 for the first length.
- **Ends.** Both paths × ten gestures × Value or Size × typed 14 or untouched. The test checks one recorded reason, the receipt when text is taken or kept, then a digit and disk Save. It reopens a finished sketch for the second placement, ends a new circle prompt before the stray digit, and saves again after Return in Size on the second length. The ten gestures do not imply ten distinct reasons in each text state. A typed blur takes the text before deselection, deletion, Undo, Finish or another prompt. Undo then leaves 10, whereas untouched Undo removes the placement. An empty click without text deselects. An untouched close followed by Cancel leaves the ask open, which the test checks before Escape ends it.
- **Product.** The two openings have 18 standing or no draft. The three sources are Value, Size and canvas. Inputs are 14, 0, −3, `abc`, `1/0`, unreachable 12, `0.000000001` and `12.3456789`. The taking reasons supply Return, Tab, empty click, Save button, Cmd-S and close followed by Cancel. Every made cell checks both fields, focus, the complete hand-written bar with only the path normalized, the end or still-open ask, and the exact number from disk. Retry checks selection and a click in Size. The 120 omissions are 96 standing-draft canvas cases because leaving both fields takes the draft, plus 24 bare canvas cases starting with a minus or letter, which cannot start a canvas edit.
- **Openings.** Six setups × seven actions (six submissions plus Escape) × two paths. These cover Line to Dimension, before and after the pick, an intervening Save, picks first and double-click. The two reference routes are separate. The failed reference was picks first.
- **Worker proof.** The line is 64 curves or constraints. `Win::worker_seen` counts a pending edit before draining it. Every product submission checks the path, including refusals. Escape, untouched exits and other gestures submitting no change do not prove a worker solve. The product uses 64 curves. The harness settles the worker before the next input.
- **Placement limits.** The existing fixture lists in `ask_table.rs` define 21 makers × six states × 15 keys. All 315 Worker combinations run. The 195 omissions are 15 double-click Over cases because no dimension is added, 30 duplicate part-edge references and 150 reference cases lacking suitable external arcs, circles, nonparallel lines, centrelines or axes in this fixture. Round-rim distance is outside this count. Double-click here is Length only. Initial values, signs, units, freedom sentences and post-end saved figures now have independent expectations. The placement suite still uses some prefix and drawn-label containment checks. The product, number and click tables check whole answers. The harness supplies some hits, button and tree actions and focus directly. The hidden windows exercise physical remote clicks and keys separately.

## Isolated removals

I ran `cargo test --release --offline -p solid -- dimensions::ask_ends::product:: --nocapture` with one change at a time in the idle worktree. Each exited 101 on content. I restored the bytes and verified clean status after each. Counts are passed/failed/ignored Rust tests.

| Removed | Tests | Seconds | Failing content |
|---|---:|---:|---|
| O, adoption of Size | 0/2/0 | 45 | `no-O.out:50` opening Value showed 10 for 18. 70 opening and 192 product cells failed. |
| R2, worker retry | 1/1/0 | 42 | `no-R2.out:54` Value showed 10 for refused 0. 46 product cells failed. |
| C2, whole accepted number | 1/1/0 | 42 | `no-C2.out:130` worker Size Save said 0 mm for 0.000000001. 120 product cells failed. |

## Hidden release windows

I used the reviewer’s remote helpers and fixtures in my report folder. I read whole nodes with `json=1`, checked typed text before submission and read the saved JSON. Compact output supplied selection offsets only.

- Before the line pick, after it, with Save between typing and picking, and picks first all saved **18**. The intervening file had no dimension yet. Escape and the tool-change control each saved **10**.
- On 64 curves, 0, −3, `abc` and `1/0` from each field stayed selected in the sender with both drafts intact. Return, click Size, correct to 16 and Return saved **16**. Tab then Save without correction wrote **10**.
- With the vertical line fixed at (20,20) and its tip at (20,37), 12 to the origin was refused from both fields. Tab then Save wrote **42.059482**. Correction through Size saved **40**.
- Save and Cmd-S from each field on 64 curves reported and wrote **0.000000001** and **12.3456789** in all eight combinations.
- The earlier sequences saved **[12, 20]**, **14** after Return or Tab and a later 9, **12** after Save and a later 3, and **24** after deselection, reselection and 9. The tester’s Value, Size and picks-first routes each saved **12**.

## Runs and records

Every cargo and demo run used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are differences of `date` readings. In the tables below `T` means `cargo test --release --offline -p solid --`.

| Final command | Passed/failed/ignored | Seconds |
|---|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Build passed | 1 |
| `python3 -u windows.py final` | 42/0/0 windows | 46 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::` | 503/0/0 | 1,434 |
| `T visit::` | 29/0/0 | 667 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests:: deferred_input::` | 34/0/0 | 14 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38/0/0 | 118 |
| `cargo test --release --offline -p solid-viewport` | 141/0/0 | 1 |
| `tools/gate/demos.sh` | 34/0/0 | 1,085 |

`git grep` for `sketch_size`, `Field::Dimension`, `param0`, label picks and typing helpers found additional Size input in actions and window tests, dimension typing in refresh drafts and a direct dimension edit in sections. I also ran deferred input. The viewport changes were inherited.

| Earlier command | Passed/failed/ignored | Seconds |
|---|---:|---:|
| Private main `cargo build --release --offline -p solid` | Build passed | 264 |
| `python3 control.py` | 1/0/0 window | 6 |
| `T dimensions::ask_table::probe_places dimensions::ask_ends::probe_words dimensions::ask_ends::every_ --nocapture` | 4/0/0 temporary probes | 78 |
| `T dimensions::ask_ends:: --nocapture` | 9/2/0 draft | 56 |
| `T dimensions::ask_ends::the_asks dimensions::ask_ends::every_click dimensions::ask_table::reference_placements dimensions::ask_table::smoke --nocapture` | Test import failed to compile, then 3/1/0 with the reference failure | 4, 12 |
| `T dimensions::ask_table:: dimensions::ask_ends:: --nocapture` | 36/3/0 baseline | 438 |
| `T dimensions::ask_ends:: dimensions::ask_table::reference_placements --nocapture` | 10/2/0 first repair, then 12/0/0 | 60, 58 |
| `T dimensions::ask_ends::product:: --nocapture` | 0/2/0 corrected baseline | 58 |

The first repair run exposed 20 Size Return failures and four wrong test expectations. Pick says “No outline selected” on an empty click after picks-first or double-click. I corrected that expectation separately. The restored baseline still failed 240 product and 70 opening cells.

**Records.** Both Save records are unchanged this round. Compared with `141d49ad`, only `cells.txt` lines 252 and 257, Field and Toolbar for `bad-dimension`, add “Diameter 1 stays 6 mm.” Removing that prefix reproduces the prior lines. The demos diff is empty from both `141d49ad` and `bbd29610`. The changelog describes pending text, correction in the sending field and full Save receipts. It removes both large-sketch refusal limitations and retains the other open items.

**Limits and cleanup.** I did not run the whole app crate, model or engine suites, volumes, the earlier 560-window sweep, every in-flight ordering or a constraints-only threshold fixture. The architect owns the whole app and volumes. All 43 directly managed windows including the main control returned success to remote `quit`, exited 0 and were checked gone with `pgrep`. The gate managed its own windows. All tasks finished, the tree is clean and nothing of mine is running. No push or merge.

Report and evidence are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`.