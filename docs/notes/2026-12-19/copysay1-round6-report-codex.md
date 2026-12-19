# copysay1 round 6: the Codex engineer's report

Handed back on 2026-12-19 at 00:34; saved here at once. Kept as it came.

---

# copysay1 round 6 · N-454

**Complete on `copysay1` at `cfb10d7c`.** The side first went wrong at removal. I withdrew replay and regeneration at Save, then used the support normal at removal. Both mirrored sketches now keep the picked side on disk. After an older Save, their headings agree with `main`. The failure detail still names the side before mirroring.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/round6/` beside [the report](./report-round6.md).

## Measurement and decision

I merged `main` at `8e1ce532` without conflict, then measured before editing the worktree sources. [The 90 readings](./round6/measurement.tsv) cover main, merged head and a private copy with only (c) and (d) removed. [The final 30 readings](./round6/ui-final/read.tsv) repeat the same steps. The model probe made the picks and read memory and disk. Hidden release windows opened copies of the first Saves, repeated removal and Save, and reopened copies with only the record arrays stripped. I read the whole heading and failure detail with `ui json=1`.

Each cell gives **stored / disk / heading / failure detail** in order. T and B mean “the top of Box 1” and “the bottom of Box 1”. M adds “, the copy of Mirror 1”, L adds “, copy 2 of Linear Pattern 1”, and + adds “ (removed)”. Sketch headings start with “Sketch on”. P means “Reference plane”. A dash means no file or no failure. At removal the previous Save is still on disk. Stripping changes the file while the window is still open. Plain has no repeat to remove.

| Build and support | Pick | Save | Remove | Save | Strip | Reopen |
|---|---|---|---|---|---|---|
| main top | TM – TM – | TM TM TM – | TM TM T B | TM TM T B | TM TM T B | TM TM T B |
| main bottom | BM – BM – | BM BM BM – | BM BM B T | BM BM B T | BM BM B T | BM BM B T |
| main linear | TL – TL – | TL TL TL – | TL TL T T | TL TL T T | TL TL T T | TL TL T T |
| main plain | T – T – | T T T – | T T T – | T T T – | T T T – | T T T – |
| main plane | TM – P – | TM TM P – | TM TM P B | TM TM P B | TM TM P B | TM TM P B |
| head top | TM – TM – | TM TM TM – | BM+ TM TM+ BM+ | BM+ BM+ TM+ BM+ | BM+ BM+ TM+ BM+ | BM+ BM+ BM+ BM+ |
| head bottom | BM – BM – | BM BM BM – | TM+ BM BM+ TM+ | TM+ TM+ BM+ TM+ | TM+ TM+ BM+ TM+ | TM+ TM+ TM+ TM+ |
| head linear | TL – TL – | TL TL TL – | TL+ TL TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ TL+ TL+ |
| head plain | T – T – | T T T – | T T T – | T T T – | T T T – | T T T – |
| head plane | TM – P – | TM TM P – | BM+ TM P BM+ | BM+ BM+ P BM+ | BM+ BM+ P BM+ | BM+ BM+ P BM+ |
| out top | TM – TM – | TM TM TM – | BM+ TM TM+ BM+ | BM+ BM+ TM+ BM+ | BM+ BM+ TM+ BM+ | BM+ BM+ T B |
| out bottom | BM – BM – | BM BM BM – | TM+ BM BM+ TM+ | TM+ TM+ BM+ TM+ | TM+ TM+ BM+ TM+ | TM+ TM+ B T |
| out linear | TL – TL – | TL TL TL – | TL+ TL TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ T T |
| out plain | T – T – | T T T – | T T T – | T T T – | T T T – | T T T – |
| out plane | TM – P – | TM TM P – | BM+ TM P BM+ | BM+ BM+ P BM+ | BM+ BM+ P BM+ | BM+ BM+ P B |
| final top | TM – TM – | TM TM TM – | TM+ TM TM+ BM+ | TM+ TM+ TM+ BM+ | TM+ TM+ TM+ BM+ | TM+ TM+ T B |
| final bottom | BM – BM – | BM BM BM – | BM+ BM BM+ TM+ | BM+ BM+ BM+ TM+ | BM+ BM+ BM+ TM+ | BM+ BM+ B T |
| final linear | TL – TL – | TL TL TL – | TL+ TL TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ TL+ TL+ | TL+ TL+ T T |
| final plain | T – T – | T T T – | T T T – | T T T – | T T T – | T T T – |
| final plane | TM – P – | TM TM P – | TM+ TM P BM+ | TM+ TM+ P BM+ | TM+ TM+ P BM+ | TM+ TM+ P B |

**Second branch of the ruling.** At Y = 50 the pick and first Save said top. On head and withdrawal alone, memory changed to bottom before the next Save. Y = −50 gave the reverse. Main kept the correct side. The write was in `remember_removed_names` at the old `document.rs:897–898`. It asked for words without a normal. The sketch attachment and heading used the normal. The old writer repeated the error, then replay carried it into the reopened heading. The final heading at Y = 50 is “Sketch on the top of Box 1”. Its detail begins “Sketch 1: the bottom of Box 1 is gone.” The opposite case reverses both sides. This is the split queued for `mirrorside1`.

I repeated the first 30 window readings after finding four early failure readings. The table uses the runs that waited for the selected failure detail. One final Plane Save showed the transient “Saved …” status in place of “Selected Plane 1”. Both failure fields were empty. All 30 final steps matched the expected descriptions, headings and failure details.

## Commits and files

- `20074c36` merged `main` first.
- `bb660f5f` committed the red expectations in `app/src/patterns/tests/copy_sequences.rs`, `crates/model/tests/copykept.rs` and `crates/model/tests/copykept/records.rs`.
- `bc97fcc8` removed returned-sentence detection, the missing-kind veto and the special border fallback in `crates/model/src/document.rs`. Under `document/`, `finish_edges.rs` dropped the inline mark and extra displayed sentence, `history.rs` restricted the copy wording to recorded picks, and `sketch/references.rs` restored the usual rim label without a record. `file/names.rs` writes the stored description. `file.rs` again reuses unchanged files and offset Hole rows without checking regenerated words.
- `3cf3b5a9` added `support_face_up` at `document.rs:846` and passed it to the existing maker at lines 887–888. It uses the attached sketch plane for slot zero and transforms each Plane support’s grid normal from its generating item’s coordinates.
- `cfb10d7c` updated `CHANGELOG.md` for older Saves and the failure-detail limit. No app production, engine, vendor or tap-count list edits.

## Expectations

Counts are mismatches on the merged code against the new expectations. All were zero on the final code. File counts change because different descriptions stored at removal can now remain distinct.

| Table | Before | After |
|---|---:|---:|
| Walk prefixes | 64,422 / 88,002 | 0 / 88,002 |
| Distinct files | 13,877 / 27,771 | 0 / 33,378 |
| Edit, Undo, Redo and reopen readings | 26,424 / 2,276,928 | 0 / 2,276,928 |
| Write readings | 10,305 / 140,212 | 0 / 174,448 |
| Return readings | 66,276 / 105,129 | 0 / 147,708 |
| Three repeats and double Mirror | 10 / 14 files, 40 / 75 return readings | 0 / 14, 0 / 75 |
| Older Save, rename and another loss | 594 / 729 | 0 / 729 |
| New mirrored sketch and Plane rows | 14 / 30 and 4 / 4 | 0 / 30 and 0 / 4 |
| Bad records | 261 / 261 drawings | 0 / 261 |
| Other bore and bordering piece | 1 case each | 0 each |
| Literal names and untouched bytes | 6 / 8 and 4 / 8 | 0 / 8 and 0 / 8 |
| Rename, Undo and Redo | 34 / 90 | 0 / 90 |
| Legacy grid and missing kind | 2 / 25 and 21 / 24 | 0 / 25 and 0 / 24 |
| Two losses with altered text | 1 / 12 | 0 / 12 |
| All removals and grouped removals | 12 / 2,010 and 12 / 522 | 0 / 2,010 and 0 / 522 |

In `copy_sequences.rs:48–98,416,607,640–646,680–746`, the ledger now omits departed kinds lost on an older Save, uses live names and expects the stored description on disk. A later removal can supply a new record. The returned words come from handwritten phrases. Line 839 adds the two sketch cases with Undo, Redo and byte-identical second Saves. The final walk checked 20,468 recorded picks and 19,484 returns.

Three examples of each change, with unchanged surrounding words omitted where useful.

| Change | Before | After |
|---|---|---|
| Return | Hole 1 at Point 4, copy 3 of Locating lugs (removed) | Hole 1 at Point 4 |
| Return | copy 3 of Live rails, the copy of Mirror 1 (removed) | copy 3 of Live rails |
| Return | Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end) (owner removed) | Extrude 1 edge (Line 2 / end) |
| Written after rename | Base plate top | Box 1 top |
| Written after rename | Ports at Point 4 | Hole 1 at Point 4 |
| Written after rename | copy 3 of Live rails | copy 3 of Linear Pattern 1 |
| Support stored at loss | Y = 50 sketch bottom | top |
| Support stored at loss | Y = −50 sketch top | bottom |
| Support stored at loss | Plane on deleted grid part, top of Extrude 1 (removed) | end of Extrude 1 (removed) |

In the 261 drawings, 234 lost unusable records and 27 retained a valid neighbour. Across 522 open and reopen readings, failure state, waiting row, volume and exactness matched the original head throughout. All 54 readings with a record kept their displayed words and notices. The 468 without one changed to main’s wording. The 27 neighbour cases preserved the deliberately stale stored text on Save. [Comparison](./round6/table.out)

**Record-free bytes** matched `86f62933` for all 13,894 files and 33,070,568 bytes, both unchanged and freshly serialized. [Output](./round6/comparison.out)

## Take-outs

I reversed one change at a time with no build running and restored a clean tree between runs. All three failed on content.

- [Replay restored, line 27](./round6/cut-replay.out) gave “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall” where the return expected “edge at Base plate top / Hole 1 at Point 4 wall”. All three tests failed.
- [Regeneration restored, lines 44 and 48](./round6/cut-regenerate.out) failed 8 of 30 readings. `Y=50 removed file` gave “the bottom of Box 1, the copy of Mirror 1 (removed)” instead of top. `Y=-50 removed file` gave top instead of bottom.
- [Normal removed, lines 44–45 and 50–51](./round6/cut-normal.out) failed 12 of 30. Both `removed stored` and `removed file` gave bottom at 50 and top at −50.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and ran one heavy job at a time. [Commands, date timestamps, exits and totals](./round6/runs.jsonl) include the private builds and repeated window measurements. Seconds are elapsed by `date`. Dashes indicate no test counts.

| Command or run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 8 |
| `python3 measure.py final` | 0 | — | — | — | 20 |
| `cargo test --release --offline -p solid-model` | 0 | 933 | 0 | 4 | 6,044 |
| `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh::tests::health_table:: file_commands:: working_files:: --show-output` | 0 | 493 | 0 | 0 | 7,536 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 41 | 0 | 0 | 133 |
| `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 143 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 968 |
| Private withdrawal against original 261 expectations | 101 | 0 | 1 | 0 | 24 |
| Red / green `copykept` | 101 / 0 | 4 / 16 | 12 / 0 | 0 | 15 / 21 |
| Red / green `copy_sequences` | 101 / 0 | 1 / 5 | 4 / 0 | 0 | 843 / 812 |
| Replay restored | 101 | 0 | 3 | 0 | 9 |
| Regeneration restored | 101 | 0 | 1 | 0 | 20 |
| Normal removed | 101 | 0 | 1 | 0 | 24 |
| Record-free comparison | 0 | 1 | 0 | 0 | 9 |

I did not run the engine suite because no engine file changed, the full app suite assigned elsewhere, or the four ignored measurements. Older Saves were simulated by stripping the arrays. All 70 private windows ended with remote `quit` and were absent from `pgrep`. No job of mine remains running.

## Repository

`git status --short` was [empty](./round6/status.txt). [Full output of `git log --oneline 37ee6b31..copysay1`](./round6/commits.txt) contains 85 lines including the merged history. The local round starts at the merge.

```text
cfb10d7c Describe older Saves and the mirrored failure detail
3cf3b5a9 Use the picked support normal when a repeat leaves a sketch or plane
bc97fcc8 Drop returned-sentence replay and write stored pick descriptions unchanged (N-454)
bb660f5f Expect the remaining rows after an older Save and check both mirrored sides (N-454)
20074c36 Merge branch 'main' into copysay1
```

