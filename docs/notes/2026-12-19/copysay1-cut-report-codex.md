# copysay1, the cut (round 8): the Codex engineer's report (sandbox on, 2026-12-19, ended 12:17)

# copysay1 round 8 · N-520, N-531 and N-532 · 2026-12-19

**Ready for review at `c3310ae7`.** The cut passed the go-on rule. All 279 saves matched main byte for byte. All 28 Hole notices matched the merged head. No other wording differed from main. The whole engine and model crates passed, as did the requested app tests, guards and all 39 volume comparisons.

## Measurement before committing

[cut_table.tsv](cut_table.tsv) compares main `892ca67c`, merged head `ab26729c` and the uncommitted cut. File cells point to the actual saved bytes under `r8/base`, `r8/head` and `r8/cut`. The comparison used the complete files.

| Reading | Equal to main | Hole wording changed | Other differences |
|---|---:|---:|---:|
| Stored descriptions | 279 | 0 | 0 |
| File bytes | 279 | 0 | 0 |
| Heading | 279 | 0 | 0 |
| Bar | 258 | 21 | 0 |
| Properties | 258 | 21 | 0 |
| Failure detail | 279 | 0 | 0 |
| Failure reason | 279 | 0 | 0 |
| Unknown-field warning | 279 | 0 | 0 |
| Picked-edge line | 279 | 0 | 0 |
| Hole caption | 28 | 0 | 0 |
| Hole notice | 7 | 21 | 0 |
| **Total** | **2,504** | **63** | **0** |

**Needs a window — 0 cells.** I used the app’s windowless widget tree, waited for the workers to settle, selected the row and read the full fields. I saved through the model and checked a second Save after reopening. These are test-binary readings. I did not launch the app.

The [input list](r8/inputs.tsv) covers the round 7 cases including both two-turn directions, both failed-Hole directions, renames, Edges, the seven removealone1 drawings and BP’s 32 saved inputs. The retained-edge edit used the refreshed first slot and BP’s second pick through `apply_repick`. The [21 changed notices](r8/notices.tsv) are listed individually with the complete sentence before and after. Each accounts for three changed cells, in the notice, bar and Properties. The 25 standard arrangements and three additional nested, point and terrace cases all matched the head.

BP’s upper rim now says “Chamfer 1: edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed”. The lower rim says “bottom”. The ordinary “is gone” detail and Edges’ rewrite of a retained pick still follow main, including its known limitations.

For `bp-cause-failed-input`, main and the cut both reported “1 unrecognised field (removed_repeats). Save will not keep it”. Both wrote the same 1,470 bytes, keeping `removed_owners` and dropping `removed_repeats`. The merged head wrote 1,514 bytes with both keys.

## Commits and source changes

[Full `git log --oneline 399e1b38..HEAD`, 28 lines](r8/commits.txt). The branch commits are

```text
c3310ae7 Keep Hole copy notices and restore main's pick words and owner records (N-532)
ab26729c Merge branch 'main' into copysay1
```

The merge was clean. Git combined `CHANGELOG.md` and `crates/engine/tests/finish.rs` automatically. Main moved to `c4a55ca1` during testing, with no changes under `app/` or `crates/`.

**What came out**

- Engine `names.rs` lost the repeat record and unused copy check. `edge_set.rs` stopped merging repeat records.
- Model `document.rs`, `document/delete_plan.rs` and `document/finish.rs` returned to main’s owner handling and three removal callers. The branch’s removal primitive and repeat lookup are gone. `document/finish_edges.rs`, `document/history.rs` and `document/sketch/references.rs` lost their special wording paths.
- Model `file.rs` and `file/names.rs` returned to main’s reader and writer. The new key, validation, warning and serialization are gone.
- App `tests/seam.rs` and model `tests/removealone1.rs` returned to main. `copy_sequences.rs`, `copykept.rs`, `copykept/records.rs`, `copysay.rs` and `round_part_dimensions.rs` now check main’s surviving-row wording, stored descriptions and owner pairs. Five unused `drawings__*` fixtures went with the record tests. The changelog keeps the Hole notices and restores main’s missing-copy limitation.

**What remains in [the source diff against main](r8/final-source.diff)**

- Engine `bindings.rs` names the drill and the earlier cut. `finish.rs` names a missed entry. `hole_copies.rs` builds the notice. `names.rs` and `repeat.rs` carry live row names and kinds. `pick_words.rs` shares the place and entry wording with picks. `lib.rs` exports those types. `mesh_engine.rs` supplies a test repeat’s name.
- Model `document.rs`, `document/patterns.rs` and `document/planes.rs` pass the repeat label into recipes and previews.
- App `patterns.rs` uses the engine’s sentence and passes the preview label. `fields.rs` corrects a comment. `combine.rs`, `patterns/tests.rs`, `patterns/tests/copysay.rs` and `tests/copy_words.rs` contain notice expectations, registration and source checks. `patterns/tests/copy_sequences.rs` keeps the edit and Save walk. `fields/tests.rs` retains an earlier test of rounded dimension digits.

## Tests

[Name comparison](r8/names.out) found 3,048 tests on main, 3,076 on the merged head and 3,071 after the cut. Every main test remains. I added `a_failed_hole_keeps_the_picked_side_in_the_chamfer_reason` for both directions before and after reopening. The two-turn, absent-original and seven removal controls remain. The app walk passed all 88,002 prefixes and 27,771 distinct files.

| Removed test | Reason |
|---|---|
| `a_row_taken_out_by_a_way_not_yet_written_keeps_its_copys_words` | Called the deleted removal primitive directly. |
| `only_the_removal_primitive_shortens_the_live_item_list` | Required all removals to use that primitive. |
| `bad_entries_leave_the_named_pick_and_every_body_alone` | Tested the removed repeat parser’s 261 cases. |
| `a_stale_pair_cannot_detach_the_sketch_or_lose_the_plane` | Expected special handling of stale repeat records. |
| `a_loss_replaces_stale_records_in_memory_even_before_save` | Required a repeat record to be replaced on removal. |
| `a_live_slot_has_no_removed_repeat_but_an_edge_end_can_have_one` | Required repeat records on particular slots and edge ends. |

## Take-out

Restoring main’s 180° circular notice failed `every_notice_about_an_entry_names_it_as_a_picks_words_do` at `app/src/patterns/tests/copysay.rs:172:5`. [Two of 75 cells failed](r8/takeout-red.out), Properties and status, with the same difference.

```text
got   "1 of 2 holes cut. The copy turned 180° lands off the part and removes nothing: check the pattern's spacing, count or plane"
typed "1 of 2 holes cut. Copy 2 lands off the part and removes nothing: check the pattern's spacing, count or plane"
```

I restored the source before the final runs. The same test passed.

## Runs

[Exact commands, timestamps from `date` and exits](r8/runs.jsonl). Cargo used release, offline, four build jobs and four test threads. Heavy runs were sequential.

| Final run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo test -p solid-engine --no-fail-fast` | 0 | 480 | 0 | 0 | 565 |
| `cargo test -p solid-model --no-fail-fast` | 0 | 934 | 0 | 4 | 5,688 |
| App guards · seam, clocks, temp_places, sources, new_features, window, demo_lines | 0 | 44 | 0 | 0 | 70 |
| App · patterns::, finish::, tree_menu:: | 0 | 195 | 0 | 0 | 1,018 |
| `tools/gate/volumes.sh` · bodies | 0 | 39 | 0 | 0 | 235 |

| Preparation and evidence | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Private main build missing embedded samples | 101 | — | — | — | 244 |
| Main probe after adding main’s samples | 0 | 2 | 0 | 0 | 235 |
| Merged-head probe | 0 | 2 | 0 | 0 | 180 |
| Uncommitted-cut probe | 0 | 2 | 0 | 0 | 214 |
| Focused model tests | 0 | 19 | 0 | 0 | 28 |
| Short app sequences | 0 | 4 | 0 | 0 | 33 |
| New failed-Hole regression | 0 | 1 | 0 | 0 | 3 |
| First take-out, compile error E0599 on deleted `point_description` | 101 | — | — | — | 3 |
| Corrected take-out on wording | 101 | 0 | 1 | 0 | 16 |

I did not run demos, launch windows or use `pgrep` under N-531. I did not run the whole app crate or the four ignored model measurements. No sandbox step was refused on this restart. All my commands finished. [`git status --short`](r8/status.txt) was empty. The commits are local.

