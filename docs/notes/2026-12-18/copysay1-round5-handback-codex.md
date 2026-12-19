# copysay1, round 5, the fresh engineer (head `37ee6b31`, three commits on `86f62933`): the Codex engineer's hand-back

Handed back on 2026-12-16 in the evening; saved here on 2026-12-18 (15:49), the architect's session having been out between. The engineer's last message, kept as it came.

---

# copysay1 round 5 — N-435 and N-436

**Both repairs passed at `37ee6b311119bf4b038db13d7168c107b3be611d`.** The red walk failed on 26,676 of 88,002 prefixes and 10,395 of 33,378 distinct files. The repaired walk failed on zero prefixes and zero of 27,771 distinct files. All 144 new duplicate-ID cases went from red to green.

## Local commits and files

- `903c311a` committed the failing tests first. `app/src/patterns/tests/copy_sequences.rs` checks Save and return. `crates/model/tests/copykept/records.rs` generates the mixed pairs and checks both rename sequences and untouched stale files. `copykept/mirror-before.solid.unchecked` is BP’s `side-double/before.solid`. `crates/model/tests/copykept.rs:296,607` expects the displayed legacy mark and the record-backed words on reopen, respectively.
- `5e8369d7` changes `crates/model/src/file/names.rs:187–202`. The reader counts a bare ID or the first field before checking the triple. A duplicate removes any earlier entry and disqualifies later ones. The remaining validation and opening notice are unchanged.
- `37ee6b31` changes `crates/model/src/file/names.rs:59–71,121` to use the document’s displayed sentence for recorded picks and the original text for all others. `crates/model/src/file.rs:87,379,398` checks descriptions before reusing original file bytes or a version 13 offset Hole row and passes the document to the writer. `CHANGELOG.md` explains the truthful handoff, the frozen wording for renames and removals in the older version or after returning, and the trust placed in a well-formed false kind edited by hand.

## Why the names parted

In `document.rs:702–727`, the window resolves live names and removed records each time. `remember_removed_names` last set the stored sentence at loss, lines 873–898. A rename at 1517 changes only the live row. The writer quoted the old description. Once the older Save dropped the kind, `saved_pick` at 749 faithfully replayed stale words. Save now asks the same maker as the window. This leaves Undo history alone and preserves M(c) when the maker returns a sentence verbatim.

## App test expectations

All lines are in `app/src/patterns/tests/copy_sequences.rs` at the final head.

| Lines | Previous rule | New rule |
|---|---|---|
| 43, 65–81, 269, 450, 766 | The last loss fixed the saved edge sentence. | The ledger keeps that text for unrecorded picks. For recorded picks it uses its own current names and hand-written edge or support phrases. |
| 402–407, 460–469 | Even the reopened description had to equal the loss-time text. | Check unrecorded text in memory and the Save-time description on every prefix’s reopen. |
| 585–613 | Reopened picks had to equal the in-memory vectors unchanged. | Check actual first-Save bytes, shown words against the ledger, and disk descriptions against shown words. Only recorded descriptions change in the expected vectors. Compare the entire second Save. |
| 620–648 | The older return had to show the loss-time edge. | Strip only the repeat arrays. Check every recorded pick’s stored and displayed words against the pre-Save display, including dimension supports. Check the panel or dimension against the Save-time ledger. |

The walk already generated renames after losses. The model sequences also reuse the freed Box 1 name.

## Tables

| Check | Wrong on `86f62933` | Wrong after repair |
|---|---:|---:|
| Nine holders × 29 variants | 171/261 | 0/261 |
| Two rename sequences, Undo, Redo, Save, reopen and older return | 32/90 | 0/90 |
| Untouched stale Chamfer and offset Hole | 4/8 | 0/8 |
| Legacy second loss and deliberately stale sentence | 1/24 and 1/12 | 0/24 and 0/12 |
| Walk readings across 144 walks | 26,424/2,122,542 | 0/2,122,542 |
| Distinct-file write checks | 21,096/174,448 | 0/140,212 |
| Older-return checks | 62,757/147,708 | 0/105,129 |

The 171 comprise 144 mixed duplicates and 27 stale descriptions beside valid neighbours. The new pairs cross a true or false triple with two fields, four fields, a bare number or an ID alone in a list, in both orders. The prefix count includes failures on any pick of the resulting file. The walk readings count individual assertions separately.

Different edit orders now converge on identical bytes. Recorded picks went from 20,468 to 14,564 and returns from 19,484 to 13,877. The deeper chains passed 76 write and 75 return checks over 14 files. All 729 frozen-sentence checks passed.

I captured all 13,894 distinct record-free files during the red walk with a temporary print removed before commit. All 33,070,568 bytes matched both unchanged and fresh serialization on the repair. The temporary comparison test is beside the report.

## Independent take-outs

I reversed each production diff alone while idle and restored and checked the clean head before the next run.

- Without `5e8369d7`, `copykept/records.rs:181` failed 144/261. `without-reader.out:116–120` shows “the hole of Locating lugs (removed) at Point 201” where “the copy in row 2, column 2 of Locating lugs (removed)” was expected.
- Without `37ee6b31`, `copykept.rs:132` failed 32/90 rename readings. `without-writer.out:25–26,41–42` shows “Box 1 top / Hole 1” instead of “Base plate top / Ports” and “copy 3 of Linear Pattern 1” instead of “copy 3 of Live rails”, on disk and on return. Lines 55, 60, 62 and 68 show the legacy, cached and deliberately stale failures. `records.rs:181` also failed 27/261.

## Hidden windows

I checked all three full JSON fields at 10 selections per build and verified typed names before Return. The bar and Properties said the edge was gone and needed replacement. The picked-edge line used the same words. The original build reproduced Point 201 and both stale returns.

- The grid warned on opening, omitted both repeat entries on Save, kept owner 3 and reopened without that warning. Both readings said “Extrude 1, the copy in row 2, column 2 of Locating lugs (removed) edge (Line 2 / end)”.
- After removing Locating lugs, renaming Box 1 and Hole 1, and giving Sketch 1 the name Box 1, the selection, file, reopen and older return agreed on “edge at Base plate top / Ports at Point 4, copy 3 of Locating lugs (removed) wall”.
- After removing Mirror 1 and renaming the stock and inner pattern, those readings agreed on “edge at Base plate top / Hole 1 at Point 4, copy 3 of Live rails, the copy of Mirror 1 (removed) wall”.

## Runs

`T` means `cargo test --release --offline`, `C` means `T -p solid-model --test copykept`, and `B` means `cargo build --release --offline -p solid -p solid-remote-client`. Both thread limits were four. Seconds come from `date`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Red T -p solid -- every_order_of_renames_and_losses_speaks_from_the_rows --nocapture | 101 | 0 | 1 | 0 | 891 |
| Red C -- --nocapture | 101 | 10 | 5 | 0 | 19 |
| Red B | 0 | — | — | — | 1 |
| python3 windows.py red, reproductions | 0 | 8 windows | 0 | — | 46 |
| Both repairs C -- --nocapture | 0 | 15 | 0 | 0 | 22 |
| T -p solid-model --test r5_compare_bytes -- --nocapture | 0 | 1 | 0 | 0 | 2 |
| Reader out C -- --nocapture | 101 | 14 | 1 | 0 | 23 |
| Writer out C -- --nocapture | 101 | 10 | 5 | 0 | 26 |
| C | 0 | 15 | 0 | 0 | 24 |
| B | 0 | — | — | — | 6 |
| python3 windows.py green | 0 | 8 windows | 0 | — | 69 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 151 |
| T -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files:: --show-output | 0 | 480 | 0 | 0 | 7,510 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 119 |
| tools/gate/demos.sh | 0 | 34 | 0 | 0 | 895 |
| T -p solid-model --no-fail-fast | 0 | 932 | 0 | 4 | 4,382 |

All requested runs completed. I simulated the older Save by removing only the repeat arrays. I did not run older binaries, the entire app or engine suite, or the four ignored measurements.

**End state** — Clean `copysay1`, local commits only. All 16 private windows ended with remote `quit`, exited 0 and were absent from `pgrep`. The demo gate managed its own windows. Nothing of mine is running. Evidence is beside `report.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/`.