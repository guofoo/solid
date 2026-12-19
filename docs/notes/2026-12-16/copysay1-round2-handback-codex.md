# copysay1, round 2 (N-397, taken over under N-404): the Codex engineer's hand-back, 2026-12-15 21:55 to 2026-12-16 00:33

The engineer's last message, kept as it came (a fresh Codex engineer who took the branch at `7cb7eb1d`). Its report, logs and scripts are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`.

---

# copysay1 round 2 hand-back

**Ready for independent review at `ad41f66d94adb6bc9a8d8493d29179073f803943`.** I found two faults in the inherited repair. `f39ef701` rewrote descriptions after removal from the Undo snapshot. A rename in the same group left the previous name in 435 of 522 readings. A dimension to a copied bore rebuilt its own rim label and lost the copy in 18 of 30 readings. The six-holder table also missed three row kinds, skipped the Undo notice and saved before Redo. The stopped engineer’s baseline guard script copied the repaired predicate, so its green result did not test the old guard.

## Commits

- I inherited round 1 through `2a3f46d8`, the `3dcc850e` merge, `f39ef701` and the `7cb7eb1d` merge. I kept the six new app cases, colon rule and legacy fixtures. I kept the direct removal probe to exercise the shared operation independently of the commands.
- `6c450b16` merged `main` at `a270cbf3`. Only instructions and documentation had advanced since the prior merge. Later changes on `main` are outside this head.
- `6d5eafbb` added the failing grouped-edit and rim tests and expanded the holder table. `54837f07` added a check for direct row removals.
- `b6617a3d` moved the write before removal and removed the Undo-based reconstruction. `90d0d05f` fixed the dimension and rebuild notice for a copied rim. I included this because it is another saved pick that lost the copy’s name.
- `ad41f66d` updated the changelog, including both open problems and the limits of the source check.

## What now happens

In `crates/model/src/document.rs`, `Document::take_rows_out` calls `remember_removed_names` before changing the item list. It checks every surviving `Item::pick_names` slot, including face parents and edge ends. For a departing nonzero instance it writes `PickName::description` through `pick_words_now`, `face_words` and the engine’s `RepeatKind::place`, using the live kind and name. A pick with an owner already gone retains its saved text. No format change or interpretation of old numbers. A file opened with the grid already gone can still say “copy 202”.

I traced the nine holder kinds through `file/names.rs`. They are Fillet and Chamfer edges, Shell openings, Hole faces and distance edges, sketch support and projected edges, Plane references, Cut or Union Up to Face, Pattern direction or axis, and Mirror face. Draft is an Extrude setting. The table exercises each kind, with a separate converted-rim test in sketch slot 1. It does not exercise every subtype or slot combination.

The two row operations are `Removal::Splice` and `Removal::Delete`.

- Remove Feature (`release`) and Delete only (`delete_rows`, also `delete_features`) splice out the repeat, leaving its source and surviving picks. `delete_unasked` tries the same operation and can fall back to a plan if no question is required. I tested this wrapper directly. The window asks when there are dependants.
- `remove` and `remove_parts` delete trees, including eligible tools. A heading takes the in-part holders. Separate sketches and planes can survive deletion of that part alone. Cut and Union deletion can take tool trees. Intersect releases its tools. `delete_planned` splices surviving stock and deletes the remaining named rows. All nine holders in these drawings go with the dependent plan.
- `repeated_by` blocks releasing a feature seed, `repeated_feature_refusal` blocks ordinary Delete and `seed_insertion_refusal` blocks insertion there. Whole-body repeats can pass through a changed input. Pattern edits preserve the source. Turning off Mirror’s Keep, suppression and count changes leave the repeat row present. Undo and Redo exchange complete states, including the old and rewritten descriptions respectively.

The removal enum has exhaustive matches. A separate source tripwire flags direct vector removals in the document modules. It caught an injected bypass. It cannot prove every possible future mutation. The app’s word tripwire again catches `copy: {n}` and `row: {n}`, with the exact `recovery copy: {e}` message checked both ways. Split assembly, constants, helpers, ordinals and plurals can evade it.

## Evidence I reproduced

I checked all three embedded documents against BP’s parsed JSON. I read the old scripts and logs, then made my own baseline in a `2a3f46d8` archive. The inherited BP and holder tables had 14/22 and 560/1,260 wrong. The expanded tables gave the following results.

| Table | Wrong on 2a3f46d8 | Wrong on final head |
|---|---:|---:|
| BP sequences and already-removed file | 14/25 | 0/25 |
| Five calls × nine holders × two repeats × three saved states | 812/2,010 | 0/2,010 |
| Rename and removal grouped | 435/522 | 0/522 |
| Round-rim dimension and error | 18/30 | 0/30 |
| App notices, 25 drawings × three readings | 0/75 | 0/75 |

Of 270 drawings, 96 lose the holder and 174 keep it. Current, legacy and renamed picks are checked against handwritten words after removal, Undo, Redo and reopening. The model checks the failure sentence within history and the Properties description input. The app checks caption and Properties equality and a status prefix. The existing 28 and 2,436 cell tables passed. The six added drawings cover Mirror too close, Circular off-part, a one-direction row too close, coinciding and off-part, and Point 1 landing on Point 4. All six were possible. Identical points in one unrepeated Hole are drilled once.

I ran `win/replay.py` on private copies of BP’s two inputs, adapting the old driver to assert whole JSON readings and check exits. I verified “Locating lugs” before Return. Standing and Undo showed “1 edge picked” with the corresponding edge below. Removal, Redo and reopening gave these failures on the bar and in Properties.

- “Chamfer 1: Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end) (owner removed) is gone. The saved pick needs a replacement.”
- “Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs wall (owner removed) is gone. The saved pick needs a replacement.”

I checked both saved descriptions and compared `win/readings.txt` with the stopped engineer’s readings. They matched. The picked-edge line still omits “(owner removed)”. Failure on the original after removing a repeat is also on main and remains for `removealone1`.

## Runs

All my Cargo and gate commands used four build and four test threads, offline release. Counts are passed / failed / ignored. Seconds come from `date +%s`. Below, `T` means `cargo test --release --offline`. Logs, `starts`, `times` and scripts are beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`.

| My final-head command | Result | Seconds |
|---|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 13 |
| `T --no-run -p solid -p solid-model -p solid-engine` | exit 0 | 79 |
| `T -p solid-model --no-fail-fast` | 918 / 0 / 4 | 6,115 |
| `T -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::sources::copy_words::` | 290 / 0 / 0 | 344 |
| `T -p solid-model --test copysay --test copywords --test copykept --test round_part_dimensions` | 15 / 0 / 0 | 123 |
| `T -p solid-engine --no-fail-fast` | 464 / 0 / 0 | 434 |
| `T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 39 / 0 / 0 | 115 |
| `tools/gate/volumes.sh` | 39 matched, 0 skipped | 272 |
| `tools/gate/demos.sh` | 34 / 0 / 0 | 959 |
| `python3 "$reportroot/win/replay.py"` | 2 sequences, 4 clean exits | 11 |

I checked the previous `7cb7eb1d` script, timing summary and Cargo output. The same builds took 0 and 26 s, the app subset 290/0/0 in 264 s, the three model tables without round dimensions 7/0/0 in 76 s and engine 464/0/0 in 341 s. The interrupted model run had 97 summaries and no final result. I reran everything above on my head, the whole model once.

| My baseline or development command | Result | Seconds |
|---|---:|---:|
| `2a3f46d8` · `T -p solid-model --test copykept` | 0 / 2 / 0 | 219 |
| Same · `T -p solid-model --lib a_way_not_yet_written` | 0 / 1 / 0 | 10 |
| Same · `T -p solid -- patterns::tests::copysay::` | 1 / 0 / 0 | 113 |
| Same · `T -p solid -- tests::sources::copy_words::` | 2 / 1 / 0 | 2 |
| Same, expanded · `T --no-fail-fast -p solid-model --test copykept --test round_part_dimensions` | 5 / 4 / 0 | 20 |
| Same · `T -p solid-model --test copykept only_the_removal` | 0 / 1 / 0 | 4 |
| `6c450b16` plus tests · `T -p solid-model --test copykept` | 2 / 1 / 0 | 18 |
| Same · `T -p solid-model --test round_part_dimensions a_dimension_to_a_removed_copy` | 0 / 1 / 0 each | 2, 3 |
| Same · expanded command above, then working repair | 7 / 2 / 0, then 9 / 0 / 0 | 18, 24 |
| Working repair · `T -p solid-model --test copykept only_the_removal` | 1 / 0 / 0 | 3 |

The first rim run failed in setup because I used the unplaced top face. I corrected the position and counted only the subsequent content failures.

## My isolated take-outs

I changed one thing at a time in a final-head archive with its own target. Each command exited 101 on the indicated assertion. I restored and compared `app` and `crates` against the clean head after each change.

| Change and command | Result | Seconds |
|---|---:|---:|
| Skip description assignment · `T -p solid-model --test copykept --test round_part_dimensions --no-fail-fast` | 6 / 4 / 0 | 168 |
| Same change · `T -p solid-model --lib a_way_not_yet_written` | 0 / 1 / 0 | 8 |
| Restore inherited removal · `T -p solid-model --test copykept a_group_keeps` | 0 / 1 / 0 | 9 |
| Add raw removal · `T -p solid-model --test copykept only_the_removal` | 0 / 1 / 0 | 6 |
| Remove rim fallback · `T -p solid-model --test round_part_dimensions a_dimension_to_a_removed_copy` | 0 / 1 / 0 | 7 |
| Remove colon only · `T -p solid -- tests::sources::copy_words::` | 1 / 2 / 0 | 82 |

Skipping the write brought back “copy 202” and the old name, failing 14/25, 812/2,010, 435/522 and 12/30. The direct probe retained “words saved long ago”. Restoring the inherited implementation alone failed 435/522. The raw bypass added an unexpected retain site. Removing the rim fallback lost the copy in 18/30. Removing the colon missed `copy: {n}` and left the recovery exception unmatched.

## End state

`git diff a270cbf3 HEAD -- demos/ tools/gate/ vendor/` and `git status --short` are empty. No push. I did not run the whole app crate, the workspace or round 1’s unrelated take-outs. The architect owns the whole app run. The gate managed its own windows. My four direct windows, PIDs 226, 562, 709 and 1604, each acknowledged remote `quit`, exited zero and were confirmed absent by `pgrep`. All my foreground tasks finished. Nothing of mine is running.