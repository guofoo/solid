# finishsay1 after stage 2 (law N, the merge of main, the bar's late answer measured): hand-back of the Codex engineer, 2026-12-15, 18:48

The engineer's last message, kept as it came. Its full report and run ledger is
`finishsay1-stage2b-evidence/report3.md`; its folder is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage3/`.
Ruled in decision N-394.

---

**Final head `7415e8b01ea550a82f91bfb7a5a9b04b8f0c99ef` on `finishsay1`.** All requested final-head runs passed. The two late-answer sightings have different causes, so I stopped that repair at measurement.

[Full report and run ledger](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report3.md) · [Final evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage3/verified/)

## 1. Commits and merge

| Commit | Change |
|---|---|
| `6784c5a9` | Merged `main` at `b63f97fd` |
| `df259e11` | Law N, formatter, receipts and tables |
| `4faa3bb1` | Recorded the stale Chamfer selection under Still open |
| `f6ec5b5e` | Full-precision conversion expectations and another floor boundary |
| `7415e8b0` | Distinguished projected and typed Section offsets |

The sole merge conflict was the closing brace shared by the two additions to `app/src/tests/sources.rs`. I retained both guard bodies, all 22 field-commit callers and the copy-words module. An ordered comparison verified all 204 lines from our parent and 299 from theirs.

I checked the automatic merges.

- **Deferred input.** The edit gate checks a typed exit before holding it and again during replay. A refusal stops the batch. `waited_for_part` continues to remember the rebuild until replay drains.
- **Dimensions and sketch UI.** The gate masks unchecked geometry and checks input before drawing, keys, Size or Apply. The point and corner formatters remain independent.
- **Fields.** The gate precedes non-Escape field exits.
- **Patterns.** Preview tags use the document's repeat kind and grid names use the engine's mapping. The existing circular ordinal boundary remains.
- **Changelog.** Both branches' entries and limitations survive.

`main` advanced again during verification. I did not perform another merge.

## 2. Law N

`fields::field_number` now gives the shortest decimal that reads back as the stored `f64`. Both signed zeros read `0`. The former six-decimal fallback lost stored digits.

`fields::show_number` gives zero below `solid_engine::SMALLEST_LENGTH`, otherwise three decimals, or six where three would erase the reading. Trailing fractional zeros are trimmed. No scientific notation, drill formatter or caller-supplied scale remains. `computed_component` and `computed_pair` are gone.

The stored-value changes cover:

- Linear Pattern spacing along X, a picked edge and a cylinder.
- Circular Pattern sweep and Rib thickness.
- Single and multiple sketch Fillet corner receipts.
- Stored sketch constraint annotations.
- Combination density sentences for the result, base and unused inputs.

### A distinction the existing code required

Editable geometry needs six-place precision. The first broad run caught three Hole panel failures and 34 sketch-edit cases affected by comparing the solver's answer digit for digit.

`geometry_field` therefore preserves the established editable precision for solved outline dimensions and centres, corners, sketch points and flat Hole offsets, with the new zero floor. These derived fields can lose digits beyond six, even when a position was originally entered by hand. Direct stored feature parameters retain every digit.

Section now distinguishes typed offsets from projected or dragged offsets, including through Escape. Its plane equation retains full precision.

The engine's drill formatter and Hole report are untouched.

### Expectations

Restored `measurement/tests.rs` and `measurement/geometry.rs` byte for byte from the merged `main`, including:

- `overlapping_coplanar_faces_touch_regardless_of_where_each_was_clicked`, its zero overlay and parallel-face sentence.
- The original zero assertions in `only_replacing_a_measured_body_clears_the_preview_rim_and_explains_why` and `the_same_two_rim_picks_are_remeasured_on_the_exact_cylinder`.

The expectations kept changed are:

| Case | Expected | Law |
|---|---|---|
| Stored `1e-7` | `0.0000001` | a |
| Stored `0.1 + 0.2` | `0.30000000000000004` | a |
| One radian, angle and rotation | `57.29577951308232` degrees, with the appropriate sign | a |
| One third inch, position, Width and Centre Y | `8.466666666666667` mm, with the appropriate sign | a |
| Negative small reading | `-0.0001` | b |
| Two flat rectangular sketches | `0.00011` and `0.000003` mm² | b |
| Centred Hole and projected point | `0` and `Point 2 at (-12, 0)` | b |

The six sketch-closing tests that previously used formatted zero retain their independent `0.0005` construction boundary. They cover squaring, closing-click cues, `rz9_held_hairs`, `rz9_rounding_edge`, N-177 and N-181. Changing displayed precision must not change their construction decisions.

The formatter tests cover both signs at `0.0000005`, `0.0000009`, `0.000001`, `0.0004`, `0.0005` and `0.00012349`. The subnormal and `1e-20` round trips belong to `field_number`.

### Tables

The field-builder walk checked **1,257 field texts across 12 represented row kinds**. Seven Torus combinations were refused by the shape. The existing Return walk reached 101 fields across 13 kinds during development.

The field lists do not supply per-field minima or a mapping to creation receipts and row captions. I used the permitted three-pattern fallback for the end-to-end table.

Six cells exercise the three directions at `0.000001` and `4.12345678` through the actual tool, row, edge and field actions.

One qualification emerged. A radial Hole's cylinder spacing sentence is constructed, then replaced by its copy report before display. The table checks the pending creation and the actual final report separately. The captions are `Linear Pattern 1 (1 of 3 cut)` and `Linear Pattern 1 (3 of 3 cut)`.

I did not establish every numeric field's minimum across all four surfaces.

## 3. The late answer

[Measurement source](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage3/lateProbe.rs) · [Complete readings](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage3/late2.txt)

The probes ran in a private archive of `df259e11` with its own target. They held and released the existing workers' answers without changing production code.

### N-374 — the stack reads too early

I opened BJ's stack, settled the old round, drew the bar at 760, pressed Chamfer, entered the size, picked the edge and pressed Return. Display and nested builds passed through. History was held.

`Window::settle` returned before any of the three histories was installed. The bar already said:

> Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body

All three Fillet failures followed, each without its “Showing Box” ending.

Releasing the first history reproduced the node's exact missing-two-endings condition. The successful controlled run had six deliveries because requests can overlap.

| History deliveries | Endings present |
|---:|---|
| 0 | None |
| 1 | Showing Box 2 |
| 2 | Showing Box 2 |
| 3 | Showing Box 2 and Box 3 |
| 4 | Showing Box 2 and Box 3 |
| 5 | Showing Box 2 and Box 3 |
| 6 | All three |

Roots 5, 7 and 9 supplied the respective histories. **Each ending appeared when its history was installed, without another click.**

`replies.rs::take_built` installs history and calls `publish_notices`. `refresh.rs::compose_status` recomputes the health pieces. `health.rs::part_sentence` can then name the surviving body.

The incomplete sentence lasts until the relevant history is taken. `finish/reach_table.rs::Window::settle` checks pending bodies, commands and visible checking marks, but does not require those failed roots' histories.

The first diagnostic run incorrectly assumed three queued messages meant three distinct histories. It reached the normal deadline. The corrected probe counted installed roots and passed.

### N-380 — a selected row retains its old answer

I opened the reviewer's saved Count 2 document, released display, held nested builds and history, and clicked Chamfer 1 through the list. I repeated this with both release orders.

The bar read:

> Selected Chamfer 1. Checking the input to Chamfer 1. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick

After history arrived, Properties read:

> Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall is gone. The saved pick needs a replacement. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick

The bar retained its earlier answer through both arrivals, the completed round and ten more signal/refit cycles. Reselecting the row immediately gave the complete failure. There is no timer that expires the stale text.

`combine.rs::failure_note` produces `CheckingInput` while a feature input is pending. `selection.rs::gesture_status` reserves that failure against duplicate reporting, and `with_row` stores the rendered words. `split_row` passes them to `refresh.rs::publish_with_target`.

Properties reads the live reason in `refresh_measure`. `compose_status` rebuilds health and own notices but retains the selected row's saved words.

**These are different causes.** The stack's publisher already hears its answer. The early Chamfer selection retains a snapshot.

Under the one-cause condition, I stopped at measurement. I added the user-visible Chamfer problem to Still open. I changed neither the publisher nor the node's wait, visit or worker replies. The node test therefore retains its timing risk despite passing on this head. A future correction should require the current failed-root histories in that test and separately retain the source of a pending selected-row answer for recomposition.

## 4. Independent take-outs

Each removal was made alone with no build running, restored byte for byte, and followed by an empty `git status --short`.

| Removed | Passed | Failed | Ignored | Seconds | Content failure |
|---|---:|---:|---:|---:|---|
| Projected Section formatting | 0 | 1 | 0 | 6 | `21.881217182725038` instead of `21.881217` |
| Model floor | 1 | 2 | 0 | 10 | `0.000001` instead of zero at `0.0000009`, and Hole Y `-0` |
| Pattern spacing formatting | 0 | 1 | 0 | 17 | Three of six cells said `4.123 mm apart` |
| Full stored precision | 0 | 5 | 0 | 5 | 144 of 1,257 field texts wrong, plus formatter, Fillet, density and conversion failures |

The minimum spacing itself fits both formatters. The longer spacing is what detects substitution of `show_number`.

No late-answer take-out was run because I made no late-answer repair.

## 5. Final-head verification

All commands ran offline with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds come from `date`.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | Exit 0 | — | — | 2 |
| Section and offset checks | 12 | 0 | 0 | 6 |
| Source guards | 39 | 0 | 0 | 72 |
| Tagged sketch readings | 1 | 0 | 0 | 0 |
| Bar and finishing tables | 144 | 0 | 0 | 378 |
| Fields, measurements, edit gate and related tests | 264 | 0 | 0 | 954 |
| Whole engine crate | 465 | 0 | 0 | 326 |
| Volumes | 39 | 0 | 0 | 222 |
| Demos | 34 | 0 | 0 | 885 |
| Additional hidden number cases | 2 | 0 | — | 3 |
| Earlier hidden replays | 30 | 0 | — | 124 |
| JSON and closure audit | Exit 0 | — | — | 1 |

Commands:

```sh
cargo build --release --offline -p solid -p solid-remote-client
cargo test --release --offline -p solid -- inspect_view:: fields::tests::panels::section_offset
cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
cargo test --release --offline -p solid -- selecting_and_finishing_a_sketch_keeps_the_tags_words
cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::
cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions::
cargo test --release --offline -p solid-engine --no-fail-fast
tools/gate/volumes.sh
tools/gate/demos.sh
```

The report contains the complete command ledger for development, failed runs, removals and replays. Earlier failures included the projection and solver regressions, the old converted-value expectation, and demo v0.12's oblique Section offset. All were corrected and rerun.

## 6. Hidden windows

The final batch used 32 private hidden windows. The audit matched 21 whole panel notices and 147 nonempty statuses, comprising 123 one-line, four two-line and 20 three-line readings.

The additional number cases read:

- `Linear Pattern 1: 3 of Box 1 along X, 0.000001 mm apart`
- `Hole centred on its face` — X and Y changed from 4 and 2 to 0 and 0.
- `the front of Box 2 to the front of Box 1: 0 mm. Face angle 0°. Faces parallel, 0 mm apart` on the two overlapping Box fronts turned 90° about Z.

Both Sketch on Face routes gave the same answers for the cylinder wall, edge, body row, hidden row, rolled-back row and failed row. The cylinder read “The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it.” The stale rebuild pick said “The displayed part changed while it was being rebuilt. Pick it again”.

The 760-point hidden-part directions included:

- “Selected Union 1. The bodies do not touch. There is more: show Part 1, then select Linear Pattern 1 in the tree”
- “Selected Linear Pattern 1. Read the notice in Properties. Show Part 2, then select Union 1 in the tree”
- “There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree”

Loft said “Pick the first closed sketch section for Loft.” Plane said “The two plane faces are not parallel.”

The same hidden-part routes ran at 1,000 and 1,320.

## 7. State left behind

- `git status --short` empty.
- `git diff main -- demos` empty.
- No changes to vendor or the model crate. Nothing pushed.
- All **96 directly driven hidden windows** across three batches ended with remote `quit`, exited successfully and were confirmed gone with `pgrep`.
- All foreground runs completed. Nothing of mine remains running.
- No whole-app run here, as instructed. The architect owns that run on the node.
- No law R work.

The remaining open issue is the stale early Chamfer selection. The stack's separate early-read risk is documented in the report.
