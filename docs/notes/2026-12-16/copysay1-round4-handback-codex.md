# copysay1, round 4: the Codex engineer's hand-back, 2026-12-16 (15:08)

The engineer's last message, kept as it came (head `86f62933`, two commits on `8659fe71`). Its commands, timings, outputs and window readings stay in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/round4/`, which a reboot clears.

---

# copysay1 round 4 — N-421

**Head `86f629335a4090cda6855b28c618365d0462c872` on `copysay1`.** All three findings reproduced on `8659fe71` and passed after repair. I committed the red tables and BP fixtures in `a6640786`, then the repair and changelog in `86f62933`. I ran the checks below myself.

## Findings and repair

1. **Stale records.** The reader accepted live row 2’s ID as a removed mirror even though the pick had no such slot. Renaming row 2 from “Extrude 1” to “Raised” and deleting Part 1 alone changed the owner but left the old mirror name. Reopening lost Sketch 2’s support and built 48 mm³. The Plane version refused Save. A loss now replaces the owner and writes the repeat only for a positive slot, clearing a stale entry otherwise.
2. **Wrong bore.** An unknown kind returned an error inside `names::read`. Its per-pick handler discarded the name before the outer `file.rs` catch. Chamfer succeeded at the stored point on another bore, giving 47,841.8731698 mm³. Without the key it failed at 47,849.2035526 mm³. Both meshes were exact.
3. **False name.** After an older Save dropped the kind, N-254 cleaning removed literal “(owner removed)” from “Rails (owner removed) East” and appended another mark to the sentence. Even “Locating lugs” got two marks.

**M(b)** reads `removed_repeats` separately after the live rows, faces and ends are known. A triple needs a departed positive slot, a matching `removed_owners` name and a known kind. Duplicate IDs lose both entries. A malformed list loses the key. Other usable entries survive. Opening names the affected holder and Save omits the unusable records. File version 45 is unchanged.

**M(c)** checks whether a departed slot lacks its kind and its recorded name occurs whole at the start or after whitespace, immediately followed by “ (removed)”. That sentence is returned verbatim, including a clause naming a bordering face. No extra mark is added. Older descriptions without that evidence still use N-254. Once the kind is lost, subsequent renames and losses cannot update the frozen sentence. Damage to older pick fields can still cause fallback to a stored point or plane. The changelog records both limits.

## Tables on unrepaired code

| Table | Result on `8659fe71` |
|---|---|
| Nine holders × 13 malformed or mixed records | 117/117 drawings failed at least one check. 27 refused to open. The tests compare complete pick records, Properties and failure sentences, failures, waiting rows, exactness and volume against controls, then Save and reopen. |
| BP bore, stale Sketch and Plane, in-memory stale pair, live slot and end-only slot | Bore and both supports failed as above. The stale pair kept IDs 2 and 3. The live slot survived incorrectly. The valid end-only record survived correctly. |
| 88,002 accepted sequences | 0/2,276,928 original readings wrong. Across 33,378 distinct files, 0/100,134 opening, record and second-Save checks wrong. |
| Drop only the key across nine names and eight chains | 58,192/106,772 readings wrong over 19,484 returned files. A further rename, loss and reopen gave 486/729 wrong. |
| BP’s four older saves | 6/8 readings wrong. I checked the four files in BP’s session and embedded one per byte-identical pair. |
| Three repeats and mirror of mirror | 0/42 written checks wrong, 30/55 returned readings wrong. My initial support point missed the stock. I corrected it and reran before counting. |
| Original and copy on one finish | Passed before repair. A separate single-face piece lost its entire bordering clause. |

All these tests passed at the final head.

## Independent take-outs

I changed one thing at a time in a private archive of `86f62933` with its own target. I verified Rust source hashes after each restoration. Each command was `cargo test --release --offline -p solid-model --test copykept` plus the filter below. Each exited 101 with 0 passed, 1 failed, 0 ignored. Lines are in `copykept/records.rs` unless noted.

| Removed and filter | Failing content | Seconds |
|---|---|---:|
| Entry isolation, `a_bad_kind_cannot_move` | 181 — row 5 succeeded at 47841.8731698, expected failed at 47849.2035526 | 142 |
| Slot check, `bad_entries_leave` | 160 — 27/117 wrong, including `Fillet not a slot: opening: []` and stray ID 99 retained | 8 |
| Pair update, `a_loss_replaces_stale` | 266 — Sketch repeats `[2, 3]`, expected `[3]` | 4 |
| Whole sentence, `older_builds_return` | `copykept.rs:132` — 6/8 wrong, including “copy 3 of Rails East (removed) wall (owner removed)” | 5 |
| Border protection, `a_returned_piece` | 372 — only “the end of Extrude 1” remained | 5 |

## Hidden windows

I replayed BP’s steps in 27 private windows, reading full JSON and verifying typed fields before Return. The run took 77 seconds. All 27 ended with remote `quit`, exit 0, and were absent from `pgrep`.

- **Sketch and Plane.** The opening bar warned about the unusable record. After “Raised” and Delete Part 1 only, Save and reopen kept Sketch 2 failed and Extrude 2 waiting, with no 48 mm³ body. Plane 1 saved and stayed failed. Both saved owners `[[2,"Raised"],[3,"Locating lugs"]]` and only `[[3,"Locating lugs","linear_grid"]]` for repeats. BP’s two damaged outputs also reopened with the warning and saved the same picks.
- **Bore.** Valid, absent and “spiral” all kept Chamfer failed at 47,849.204 mm³ before and after Save. Only “spiral” warned. All kept owner 4 “Locating lugs”. Only the valid file kept `linear_row`.
- **Older builds.** I removed each named pattern, used Undo and Redo, saved, renamed Chamfer 1 to Edge break on each private older build and saved there. Both warned, dropped only the repeat key from the pick and kept its owner and description. Their saves matched byte for byte per name. Back here, Edge break stayed failed at 47,849.204 mm³. The bar and Properties said “copy 3 of Rails (owner removed) East (removed) wall”, “copy 3 of (owner removed) (removed) wall” and “copy 3 of Locating lugs (removed) wall”. Resaving here preserved the bytes.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and measured seconds with `date`. The first two rows are private builds. All remaining rows ran at `86f62933`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `main` `6106415a` — `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 223 |
| `v0.34.5` `d80e6bd8` — same build | 0 | — | — | — | 195 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 10 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 0 | 930 | 0 | 4 | 6500 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 467 | 0 | 0 | 379 |
| `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::` | 0 | 480 | 0 | 0 | 7113 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 55 |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 197 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1121 |

The sphere nick test passed in the engine run, so I did not rerun it alone. I did not run the app’s whole crate or the four ignored model measurements. The later `main` at `da162b64` had no changes to app or crate sources from the private build.

The tree is clean. Both commits are local. Nothing of mine is running. Commands, timings, outputs and window readings are in `round4/` beside this report.