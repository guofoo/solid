# Review BP, fourth read of copysay1 (round 4, `86f62933`): the Codex reviewer's report, 2026-12-16 (18:03)

The reviewer's last message, kept as it came. Its loose evidence files and the folders its two findings name are in `review-bp-evidence-fourth/` beside this note (pictures left out; parts under `.solid.unchecked`); the rest stays in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/fourth/`, which a reboot clears (its `cuts` folder is a 3.7 GB private build and is not copied).

---

Not clean

**Wrong number on hand-edited input and false names after ordinary edits across versions.** The three third-read replays pass. I found no new loss of a pick or change of body caused by the optional key.

I reviewed `copysay1` at `86f62933`. I reused my private builds of `main` at `7316bbac` and v0.34.5 at `d80e6bd8`. The app, crates, vendor and Cargo files on main at the start, `af03418d`, matched the control. The report is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/report4.md`. Evidence paths below are relative to `fourth/` beside it.

## Findings

**1. A repeated ID can survive as a false Point 201. Hand-edited input only.**

Open `kind-head-mixedlong-input.solid`. This is a Chamfer on the last copy of a removed 2 × 2 grid of a rectangular Extrude. The sketch has four points. There is no Hole. I left the faces, saved sentence and `removed_owners` entry `[3,"Locating lugs"]` intact and supplied these two entries in `removed_repeats`.

```json
[[3,"Locating lugs","sketch_points"],[3,"Locating lugs","linear_grid",0]]
```

The first has a known but false kind. The second has an extra field. The opening said “Chamfer 1 has a removed repeat record that could not be used. Save will leave it out”. Then the bar and Properties said “Chamfer 1: Extrude 1, the hole of Locating lugs (removed) at Point 201 edge (Line 2 / end) is gone. The saved pick needs a replacement.” The picked-edge line also said Point 201. The row was “Chamfer 1 (failed)”, volume 2000 mm³.

Save kept only `[3,"Locating lugs","sketch_points"]` beside a description still saying “the copy in row 2, column 2 of Locating lugs (removed)”. Reopen repeated Point 201 without warning. Main on the same bytes said “Extrude 1 edge (Line 2 / end) is gone”. Here, deleting the key or supplying two complete triples gave the correct row and column.

At `crates/model/src/file/names.rs:170–180` the length check precedes the duplicate check. Reversing the entries, shortening one to two fields or leaving just its integer ID also let the other triple survive. A three-field neighbour with a bad label or unknown kind correctly disqualified both. Under N-421’s repeated-ID rule, count readable IDs before validating the rest of each entry. Both entries here should be omitted, leaving the pick and its saved grid sentence.

There is a second limit to validation. A single recognized but false kind is trusted. With just `sketch_points` I got the same Point 201. Changing a removed point Hole’s kind to `linear_row` gave “Hole 1 (removed), copy 5 of Hole 1 (removed)” for Point 4. These meet the current spelling and ID checks. I found no ordinary tool that authored either false kind. A known spelling alone cannot establish that the departed row had that kind.

**2. A returned sentence can already be stale when the older build receives it. Ordinary tools.**

1. On this build remove the pattern named Locating lugs under the Point 4 Chamfer. Rename Box 1 to Base plate, Hole 1 to Ports, then Sketch 1 to the freed name Box 1. Select the Chamfer, Save and reopen here.
2. The window correctly says “edge at Base plate top / Ports at Point 4, copy 3 of Locating lugs (removed) wall”. But `prior-main-edge/saved.solid` still has “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall” in `description`. The two lists correctly name ID 4, Locating lugs, with kind `linear_row`.
3. Open on main, rename Chamfer 1 to Bevel and Save. It warns that Save drops `removed_repeats`. The owner and description remain in `prior-main-edge-older/saved.solid`. Reopen here. The rows include Base plate, Ports, Box 1 and Bevel (failed). The bar says “Bevel: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall is gone. The saved pick needs a replacement.” Properties and the picked edge agree. Box 1 is now a sketch. There is no Hole 1.

Main on those returned bytes says “edge at Base plate top / Ports at Point 4 wall is gone”. The tag also reproduced the trip back. With the mirror removed and the inside pattern renamed Live rails, this build returned to “copy 3 of Linear Pattern 1” while main said “copy 3 of Live rails”.

**The timing matters.** These names changed while the kind was still available. The changelog describes later changes once it is lost. `remember_removed_names` refreshes the description at loss, and `saved_pick` at `document.rs:749–752` faithfully replays it. Refresh the stored sentence while the records still answer, so the sentence given to an older reader is true at Save.

I also renamed the live rows **after** returning. The same old names persisted through Undo, Redo and reopen. M(c) requires verbatim playback in that case. The stated frozen-sentence limit is real and branch-specific on this file. Identifying those words as a historical pick would avoid asserting that they are current. With the kind still present the names followed both edits. In a separate legacy control with the face owner itself missing and unrecorded, both builds froze the sentence. That older fallback is shared under N-322.

## Replays and other checks

- **Sketch and Plane.** Each stale input opened with “Sketch 2 has a removed repeat record that could not be used. Save will leave it out” or the same for Plane 1. Rename Extrude 1 to Raised, Delete Part 1 only, Save and reopen. Both saved `removed_owners` as `[[2,"Raised"],[3,"Locating lugs"]]` and `removed_repeats` as `[[3,"Locating lugs","linear_grid"]]`. “Sketch 2 (failed)” and “Extrude 2 (waiting for Sketch 2)” remained. No 48 mm³ body appeared. Plane 1 saved and stayed failed. The previously damaged outputs also reopened and saved with the usable records. Main kept both dependencies.
- **Wrong bore.** Valid, absent and “spiral” all kept Chamfer 1 failed at 47849.204 mm³ on all three builds. Here only “spiral” warned about the record. All kept owner 4, Locating lugs. Only the valid case kept `linear_row`. The bad case still said “copy 3 of Locating lugs (removed) wall is gone” on reopen. I correct my third report’s diagnosis. The old failure was handled per pick in `names::read` before the outer catch in `file.rs`.
- **Older readers.** All seven cases through each older reader warned, dropped the key, and kept the rest of the pick. All 14 returns showed the saved pick in the bar, Properties and picked-edge line and resaved byte for byte. “Rails (owner removed) East (removed)” and “(owner removed) (removed)” came back whole. Edge break stayed failed at 47849.204 mm³. Editing the old Chamfer to 0.5 mm kept the name. Replacing the pick there with the original Point 4 rim removed both old lists, succeeded at 47841.873 mm³ and said “1 edge picked: edge at Box 1 top / Hole 1 at Point 4 wall” here. Renaming the inner row Inner rails and removing it there left both names in the owner list but the frozen sentence still said “copy 3 of Linear Pattern 1, the copy of Mirror 1 (removed)”.
- **Names.** Rails and Rails East, Rails and Other Rails, in both orders, worked with one and both rows gone. So did two departed rows named Rails, reuse by a live sketch or Hole, “Rails (removed) East”, “(removed)”, two internal spaces and “[Rails (owner removed)] East”. A typed trailing space was trimmed at rename. “lugs” inside “Westlugs” did not pass the whole-name check.
- **Records.** Stray IDs of a live sketch, Plane and part’s root Extrude warned and went away individually. With no owner list the record went away and the old trailing mark appeared. An empty list opened quietly and survived an untouched byte-preserving Save. A parent-only slot and Grooves on just an edge end survived. Two picks on one Chamfer kept independent records for the same repeat. Corrupting one left the other intact. In a three-repeat mixture the valid neighbour survived a duplicate, unknown kind and stray. **Shared with main**, malformed older owner pairs can still drop the pick, warn about the stored point and cut the other bore at 47841.873 mm³ even without this key.
- **Edits.** Remove, Undo, rename to North, remove again and rename the holder Bevel kept one fresh record for ID 4. Two successive losses with a Save and reopen between kept North and Mirror 1. Delete only kept the holder. “Delete 2” removed the row and Chamfer. “Delete 3” removed both nested repeats and Chamfer together. The Part 1 case above removed two recorded owners together while the holder survived. Removing the outer Array left its inner Chamfer’s record intact. Removing the pattern that held a direction pick took its pick with it and Undo restored it. The 39 intermediate snapshots resaved identically with no unusable-record note.
- **Earlier cases.** All 13 ran again. Both nestings, whole-body Hole, literal names, old grid, rename, both finishes under row and mirror, and both lowered counts agreed across the selected bar, Properties and picked-edge line after the change, Redo and reopen. The grid said row 2, column 2. Lower counts left the live repeat unmarked. I compared 170 byte-identical Save–reopen–Save pairs in this run, plus the 14 older returns.

## Take-outs

I changed one thing at a time in a private archive with its own target. I verified the app and crate Rust source hashes after each restoration. Each command was `cargo test --release --offline -p solid-model --test copykept` followed by the filter below. Each exited 101 with 0 passed, 1 failed, 0 ignored. The failures were on content. Lines are in `copykept/records.rs` except where noted.

| Removed and filter | Failing reading | Seconds |
|---|---|---:|
| Entry isolation, `a_bad_kind_cannot_move` | 181 — row 5 succeeded at 47841.8731698 instead of failing at 47849.2035526, both exact | 150 |
| Slot check, `bad_entries_leave` | 160 — 27/117 wrong, “Fillet not a slot: opening: []”, stray ID 99 kept | 8 |
| Stale pair clearing, `a_loss_replaces_stale` | 266 — Sketch repeats [2, 3], expected [3] | 4 |
| Whole sentence, `older_builds_return` | `copykept.rs:132` — 6/8 wrong, “copy 3 of Rails East (removed) wall (owner removed)” | 4 |
| Border protection, `a_returned_piece` | 372 — only “the end of Extrude 1” remained, losing “the piece beside” and the grid copy | 4 |

## What the tables prove

**117 drawings.** Nine model holders on a released 2 × 2 grid each get 13 record variants. These include missing owners and mixed lists. The words and notices come from hand-written phrases in `copykept.rs`. Expected pick vectors come from the same reader on a cleaned file. The history control omits the new key. Each cell checks the holder’s opening note, unknown fields, picks, Properties, notices, root and row IDs, failures, waiting targets, mesh presence, exactness and volume to seven decimal places. It checks again after disk Save and reopen and requires clean reopening and identical second-Save bytes. The separate bore test anchors the failed exact volume to 47849.204. Common reader errors, different geometry at equal volume, wrong recognized kinds and mixed-length duplicate IDs can escape.

**Returned files.** The original 88,002 prefixes use an independent ledger and hand-written phrases. Per distinct serialization the new test writes to disk, checks reopening and every original item’s pick vector, then compares the second Save to the serialization. It simulates an older Save by stripping the ledger’s record arrays. It compares the returned serialization, stored description and displayed pick to the expected file and last saved phrase. A returned Chamfer gets a fresh history and four panel readings. A dimension gets its full constraint name. This table does not compare body volumes or exactness, drive a window or perform a real older-reader edit. The later rename and loss test expressly expects the frozen phrase. A sentence can pass that expectation while naming a live row incorrectly.

The engineer’s counts were 33,378 distinct files, 100,134 written checks, 19,484 returns and 106,772 returned readings. The test asserts zero discrepancies without pinning those totals. The four BP saves reduce to two byte-identical pairs with four readings per distinct file. Separate tests cover three repeats, mirror of mirror, original and copy on one finish, and a constructed single-face border.

## Runs

I exported `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` throughout. Seconds come from `date`. T means `cargo test --release --offline`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| cargo build --release --offline -p solid -p solid-remote-client | 0 | — | — | — | 1 |
| T -p solid-model --test copykept | 0 | 13 | 0 | 0 | 13 |
| T -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file:: | 0 | 31 | 0 | 0 | 31 |
| T -p solid-model -- every_tracked_part_round_trips | 0 | 1 | 0 | 0 | 17 |
| T -p solid-model --test sketch_file_roundtrip -- --skip every_tracked_part_round_trips | 0 | 6 | 0 | 0 | 3 |
| T -p solid-engine --no-fail-fast | 0 | 467 | 0 | 0 | 332 |
| T -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files:: | 0 | 480 | 0 | 0 | 8229 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 56 |
| tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh | 0 | 24 | 0 | 0 | 867 |
| T -p solid-model --test bp4_parts -- --nocapture, private head / main / tag | 0 each | 1 each | 0 | 0 | 125 / 128 / 140 |

**Bodies.** I rebuilt all 185 of my earlier inputs, the engineer’s 84 and 194 distinct inputs from this read. With overlap that is 463 paths and 371 distinct files. No refusal or difference across the three builds in failures, waiting targets, mesh presence, exactness or volume to seven decimal places. All 42 record variants matched their no-key controls. I rechecked 168 corresponding Save and reopen outputs on the head. These comparisons use the actual rows printed by the programs, not just their exit statuses. See `parts.out`, `parts-index.json` and `parts-{head,main,tag}.out`.

**Not run.** I did not run the entire app or model, the merged trial, the volumes gate or every demo. The engineer’s whole-model result stands. The sphere test passed in the engine run, so I did not repeat it alone. I did not rerun the unrepaired full matrices, drive every sequence through older applications, exhaust all spellings, holder subtypes, slots and edit orders, or compare mesh topology point by point. I did not produce the false-kind input through ordinary tools. One name-reuse probe first collided with an existing private output folder before launching. I reran it in a fresh folder and it passed.

**End state.** `git status --short` was empty at `86f62933`. No worktree edits or commits. The private app and crate sources compared equal after restoration. All 440 private driver windows logged remote `quit`, exited 0 and were checked absent with `pgrep`. The gate managed its own windows. I read full JSON nodes and verified typed fields before Return. Commands, timings and window evidence are in `starts`, `times`, `readings.json`, `audit.out` and `ends.txt`. Nothing I started remains running.