# copysay1, round 3: the Codex engineer's hand-back, 2026-12-16 (06:32)

The engineer's last message, kept as it came (head `8659fe71`; `main` merged at `2f35e91b`, then four commits). Its scripts, readings and outputs (`round3/`) stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`, which a reboot clears.

---

# copysay1 round 3 hand-back

**Ready for independent review at `8659fe71f2d29fa4380d83a5abcc86aafce07d1b` on `copysay1`.** Both findings reproduced on `ad41f66d`. All seven window sequences, all four take-outs and all requested final runs gave the expected results.

## Findings and repair

1. After a first loss, `remember_removed_names` skipped the pick. Removing the mirror, renaming the pattern and removing it left “Linear Pattern 1” in the sentence. Removing a whole-body pattern’s Hole froze both mentions of the pattern. Each loss now adds its own record, and a surviving row supplies its current name.
2. `saved_pick` split the saved sentence at every literal “(owner removed)”. I measured “Rails East” for “Rails (owner removed) East”, exactly the sketch’s name. Names from records now bypass that cleaning. The picked-edge line also used the stored sentence directly, missing the mark on older picks.

`d2f9b3c6` merged `main` at `2f35e91b`, including Loft `091c1645`. `4671813e` committed the failing tables. `fed9bab6` corrected the whole-part deletion expectations. `09f890f0` implemented N-410 and extended the app seam guard to the new field. `8659fe71` updated the changelog.

At splice or deletion, `Document::remember_removed_names` visits surviving pick slots, including parents and ends. Beside `removed_owners`, each pick keeps `removed_repeats` as ordered triples of id, name and kind. The optional key defaults to empty and is omitted when empty. All six kinds have file spellings. The version ceiling remains 45.

`face_words` uses the live row or its record and puts “(removed)” at the missing name. `RepeatKind::place` still decides the copy phrase. At a loss the maker treats departing rows as absent and refreshes the copy’s saved description for older readers. A later rename changes the displayed words immediately. The saved sentence is used only when the records cannot answer. The direct-removal tripwire now documents its blind spots for aliased `retain`, `Vec::truncate` and vector replacement.

**Still open.** An older file missing a repeat’s kind keeps its old sentence. After renaming and removing the second repeat, the nested fixture still says “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall (owner removed)”. Its stored text stays unchanged. An old grid can still say “copy 202”. The separate original-pick fault belongs to `removealone1`.

## Tables

I ran the tests against a private archive of `ad41f66d` before the repair. Counts below are wrong readings over total readings. The final runs passed every table.

| Table | Red on `ad41f66d` |
|---|---:|
| Chamfer sequences | 704,916 / 1,378,368 |
| Dimension sequences | 499,608 / 898,560 |
| Both holders, plain names | 133,836 / 252,992 |
| Both holders, eight other names | 1,070,688 / 2,023,936 |
| Two losses with a deliberately stale sentence | 10 / 12 |
| Older nested file | 6 / 24 |
| First review and older grid | 14 / 25 |
| Nine holders | 1,218 / 2,010 |
| Grouped rename and removal | 435 / 522 |
| Fillet and Chamfer | 20 / 28 |
| Rim dimension and error | 18 / 30 |

The two name rows subdivide the same **1,204,524 / 2,276,928** sequence readings. Eight chains × two holders × nine names gave 88,002 accepted prefixes, including 67,140 of length four. I tried rename, release and Delete only on every remaining row. Each step, Undo, Redo and reopen checked the file and whole sentences against independent names and handwritten phrases. Identical complete files shared panel evaluations. The older nested file’s six mismatches were all picked-edge lines.

**1,707 earlier expectations changed** — 14 + 1,218 + 435 + 20 + 18 above, plus two direct-removal assertions. The direct test stopped at its first mismatch on the baseline. Three examples follow.

| Before | After |
|---|---|
| Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end) (owner removed) | Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 (removed) edge (Line 2 / end) |
| edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs wall (owner removed) | edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall |
| Distance Point 1 to the centre of edge at Box 1 top / Hole 1, copy 2 of Linear Pattern 1 wall (owner removed) = 9 mm | Distance Point 1 to the centre of edge at Box 1 top / Hole 1, copy 2 of Linear Pattern 1 (removed) wall = 9 mm |

I excluded two fixture setup failures from the counts. I corrected the Hole’s local origin and projected the whole-body rim from its copied face. My first repaired run had 36 holder and six group mismatches because I expected “Pick a flat face” even when the entire support was missing. I checked the earlier output, corrected those expectations and reran both versions. A broader run found seven changed ordinary-edge notices in `refgone`, including a reversal of top and bottom. I preserved the previous ordinary-edge behavior in that path. All 45 tests in the four-program recheck passed.

## Take-outs

I changed one thing at a time in a private archive of `8659fe71` and verified restoration by source hashes each time. Each ran `cargo test --release --offline -p solid-model --test copykept records_outlive`, compiled, exited 101 and reported 0 passed, 1 failed, 0 ignored. These are the first wrong readings.

| Change | Wrong | Seconds | Actual |
|---|---:|---:|---|
| Store Mirror instead of the actual kind | 10/12 | 225 | First loss saved “edge at Box 1 top / Hole 1 at Point 4, the copy of Rails (owner removed) East (removed) wall” |
| Skip the second repeat record | 6/12 | 6 | Second loss saved “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails (owner removed) East (removed) wall” instead of naming Ports (removed) |
| Use the saved sentence for recorded losses | 7/12 | 7 | First loss showed “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails East (removed) wall (owner removed)” |
| Ignore the key on read | 2/12 | 6 | Reopen showed “earlier sentence (owner removed)” |

## Windows and files

I replayed BP’s steps on private copies, reading whole JSON nodes and checking replacement text before Return. I checked the status, caption, Properties, picked edge, Undo, Redo, saved records and reopen. Both nestings named both removals. The whole-body case named “Locating lugs” twice and “Hole 1 (removed) at Point 4”. Both “Rails (owner removed) East” and “(owner removed)” survived intact. The first review’s grid said row 2, column 2 and its renamed row said “copy 3 of Locating lugs (removed)”.

The first replay stopped because my expected status omitted the reverse nesting’s existing “8 of 12 holes cut” warning. I checked BP’s reading, added the complete warning and reran that case and the remaining five. All seven passed.

Before implementing the writer I opened a proposed key on private builds of `main` and `v0.34.5`. I repeated the comparison with four actual final files per build. Both readers warn that Save drops the unrecognised field. Within each build the row readings and parsed resaves matched the no-key controls. Older readers can still omit or misnumber a copy. All 20 of BP’s cross-resaves matched byte for byte. Across 216 paths, all 84 distinct files matched on all three builds for row failures, exactness and volumes to seven decimal places. This includes all four embedded documents.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` throughout. Seconds came from `date`. In the table, `B` means `cargo build --release --offline -p solid -p solid-remote-client`, `T` means `cargo test --release --offline` and `V` means `T -p solid-model --test volumecheck -- --nocapture` in a private archive. Dashes indicate a build.

| Head | Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|---:|
| 8659fe71 | B | 0 | — | — | — | 14 |
| 8659fe71 | `T -p solid-model --no-fail-fast` | 0 | 923 | 0 | 4 | 6,524 |
| 8659fe71 | `T -p solid-engine --no-fail-fast` | 0 | 467 | 0 | 0 | 381 |
| 8659fe71 | `T -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table::` | 0 | 415 | 0 | 0 | 6,715 |
| 8659fe71 | `T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 87 |
| 8659fe71 | `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 274 |
| 8659fe71 | `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1,424 |
| 2f35e91b | B | 0 | — | — | — | 273 |
| d80e6bd8 (v0.34.5) | B | 0 | — | — | — | 354 |
| 2f35e91b | V | 0 | 1 | 0 | 0 | 31 |
| 8659fe71 | V | 0 | 1 | 0 | 0 | 32 |
| d80e6bd8 | V | 0 | 1 | 0 | 0 | 29 |

I ran the whole model once. I did not run the four ignored measurements or the whole app crate, which the architect owns. The working tree is clean. All 55 private windows I drove ended with remote `quit`, exit 0 and a `pgrep` absence check. The unmodified demo gate handled its own windows. Nothing of mine is running. No push.

The report is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/report-round3.md`. The adjacent `round3/` folder holds the scripts, JSON readings, exit records, per-command output and `times`, including the preliminary and failed runs.