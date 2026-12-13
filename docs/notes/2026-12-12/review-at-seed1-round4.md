# Review AT of `seed1` after its fourth round (Opus, fresh), 2026-12-12, at `147ebad7`: not clean; the receipt's class once more, and this time the rule as the architect wrote it

The reviewer's report, word for word, as it reached the architect shortly before 23:39. The brief:
`review-at-seed1-round4-brief.md`. Its probe: `review-at-evidence/review_at.rs.txt`. What
followed: decision N-264 (idle is a fact of the document, never of a build's state).

---

**Not clean.** No work is lost and no part or number is wrong. The one finding is in the receipt's class: the sentence is said again, attached to an act that has nothing to do with it.

## Findings, worst first

**1. Receipt class, against the code and against ruling A as written: a second act made while a check hides an idle mark gets the idle sentence.**

- **Probe:** `review_at.rs`, run on the real `App` with the answer gate. The source is kept at /private/tmp/claude-501/s/283008210176/scratchpad/reviewAT/review_at.rs.txt.
- **Steps:**
  1. Start from the table's chain (Box 1 80x20x40, Hole 1, Linear Pattern 1, Mirror 1) with Linear Pattern 1 off. Mirror 1 reads "(Linear Pattern 1 is suppressed)".
  2. Select Mirror 1.
  3. Set Box 1's width to 7 with the answers held.
  4. Let the display answers through until Mirror 1 reads "(checking)".
  5. Make a second act, then let everything through.
- **Bar after each second act, settled:**
  - Fit: "Fit to view. Mirror 1 repeats nothing while Linear Pattern 1 is suppressed. Hole 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built"
  - Select: "Selected Hole 1. Mirror 1 repeats nothing while Linear Pattern 1 is suppressed. Hole 1 failed …"
  - Rename: "Renamed to Bore. Mirror 1 repeats nothing while Linear Pattern 1 is suppressed. Bore failed …". Within this one receipt the sentence is said, taken back while Mirror reads "(checking)", then said again.
  - Undo: "Undo edit to Hole 1. Selected Mirror 1. Mirror 1 repeats nothing while Linear Pattern 1 is suppressed"
- **Expected:** no sentence. Mirror 1 was idle before the narrowing and is idle after. With no second act, my control cell `at_one_edit_across_a_check` passes, and so does the engineer's `a_check_during_an_edit_does_not_make_an_old_idle_mark_new`.
- **Cause:** `2eb8043e` keeps the baseline per receipt (`EditStatus::idle_before`). A new receipt during the check starts from `idle_seen` while that holds the "(checking)" state.
- **Window:** I could not land an act inside the checking interval by hand. With the act sent at once, the mark had not yet gone to "(checking)" and the bar was right ("Fit to view. Hole 1 failed and is left out …"). Waiting for "(checking)" missed it, so that attempt is not evidence either way.
- **Rule or implementation?** The rule ("the sentence follows the marks shown") taken literally licenses this sentence. The extra commit `2eb8043e` says the opposite within one edit. So the rule is incomplete: a row in "(checking)" should keep the idle membership it had until the round is quiet, across receipts. The fix is in the rule first, then in the code.
- The same mechanism covers the brief's side step of a row masked for several edits.

**2. Ruling-level, minor: a row's named cause changes with no receipt.**

- Test: Hole → Mirror(Hole) → Pattern(Mirror), with Hole 1 off and then Mirror 1 off.
- Bar: "Mirror 1 suppressed". The Pattern's mark changes from "(Hole 1 is suppressed)" to "(Mirror 1 is suppressed)" and nothing is said.
- "Hole 1 enabled" then leaves the Pattern idle, silently.
- "Mirror 1 enabled. Mirror 1 repeats nothing while Hole 1 is suppressed": the Pattern's cause goes back to Hole 1, unsaid.
- Seen in the window too: after Duplicate, suppressing Linear Pattern 1 makes Mirror 1's cause change, and the bar says only "Linear Pattern 1 suppressed".
- The rule as worded compares rows, not causes, so this is allowed. I flag it as a silence the ruling lets through.

**3. Limit of D, disclosed by the engineer:** `self.ui.check_box(cx, &[id!(review_probe_at)])` added to `property_actions` escapes the inventory; `the_table_holds_every_entry` passes with it in place. A spaced `ids! (review_probe)` is caught.

## Replays (hidden window, head)

Finding 1 of the second read:
- Roll Back, then Sphere: "Added Sphere 1. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed". Then "Fit to view", "Selected Box 2", and the rename "Renamed to Other".
- Select Box 2: "Selected Box 2. Linear Pattern 1 and Mirror 1 repeat nothing …", then "Fit to view", "Renamed to Other".
- Heading: "Selected Part 2. Linear Pattern 1 and Mirror 1 repeat nothing …", then the next acts are plain.
- Select All: "Selected 2 objects: Mirror 1, Box 2. Linear Pattern 1 and Mirror 1 repeat nothing …", then the next acts are plain.

Finding 2 of the second read:
- Rename while off: "Renamed to waiting room", rows "(waiting room is suppressed)", then "Selected Mirror 1" (64000 mm3) and "Renamed to Other".
- Rename before suppressing: "waiting room suppressed. Linear Pattern 1 and Mirror 1 repeat nothing while it is", then "Selected Mirror 1".

## Rule-outs (each failed on content)

- **A** (set taken in `refresh_document` before the selection's upkeep, assertion out):
  - Sphere cell: expected the sentence in "Added Sphere 1".
  - Pick cell: "Selected Box 2".
  - `commands_with_hole_off`: Add(Box) "Added Box 3", marks [] -> [(3,2),(4,2)].
  - `commands_with_pattern_off`: [] -> [(4,3)].
  - With the assertion kept, it fails at `refresh.rs:440`: "idle marks at the window" Some([]) vs Some([(3,2),(4,2)]).
- **Extra `2eb8043e`** (adjacent comparison):
  - The engineer's test fails: "Width 7 mm. Linear Pattern 2, Mirror 1 and Mirror 2 repeat nothing while Linear Pattern 1 is suppressed …".
  - `field_receipts` fails: "Size Return: nothing became idle and the bar says: Width 7 mm. Mirror 1 repeats nothing …".
  - My `at_one_edit` cell fails the same way.
- **C** (caption predicate back): `seed_names_are_not_marks` fails: "Linear Pattern 1 is not idle and reads "Linear Pattern 1 (waiting room is suppressed)"".
- **D** (text scan back):
  - With the spaced probe in place, `the_table_holds_every_entry` passes (the escape).
  - `box_inventory_uses_tokens` fails: ["plain","comment","string"].
  - With the token scan, the inventory fails with `review_probe` extra.

## B: the generated table

- 756 cells counted from the run: 60 commands x 9 starts (180 printed per starting row) = 540, plus 6 controls x 9 = 54, plus 6 field kinds x 3 exits x 9 = 162.
- Every expectation is computed from typed marks before and after. None comes from a hand-made class. Only the Drive/Not inventory is by hand.
- Of 1,194 observed cell results (sub-steps included), 87 expect a sentence: mostly the rollback-ending acts, creations, Duplicate, Whole body and PartName.
- No Not-reason hides an act that changes suppression, whole body or chain structure. The only paths those reasons leave out change failures, which is finding 1's class, and that class is not held across receipts.

## Hand-over (item 3)

- `set_rows` is reached only from `show_tree`. Its three callers are `refresh_panels`, `take_independent_display` and `refresh_rebound_selection`.
- `set_selection` changes only selection flags.
- The panel's sentence (`idle_words`) is computed separately, from the model and failures. It is not refreshed on a reply take: it went empty while "(checking)" was shown and came back.
- The `cfg(test)` differences are the `mark` field, the assertion and `tree_rows`. The release program uses the same `marked_rows` and `rows_for_marks`.
- Walks, by reading the code: one `marked_rows` per tree shown, as at `3dd33e4c`. The old per-refresh `idle_repeats` walk is gone.

## Side steps, a line each

- Undo during a check: finding 1.
- Open during a check: "Opened idle.solid", silent. Pass.
- Newly idle beside a failure: "Linear Pattern 1 suppressed. Mirror 1 repeats nothing while it is", stays. Pass.
- Rollback before the Pattern, then the stock's width to 70: "Width 70 mm", silent. Then the banner's Roll Forward names both. Pass.
- Selecting a row after the anchor keeps the rollback: "Selected Mirror 1". Pass.
- Anchor deleted: "Deleted 2 rows: Linear Pattern 1 and Mirror 1", rollback ends. Pass.
- Anchor suppressed: "Linear Pattern 1 suppressed", then Roll Forward names Mirror 1. Pass.
- Two parts, Select All, Delete, Undo: "Undo deletion of Mirror 1 and Mirror 2. Selected 2 objects: Mirror 1, Mirror 2. Mirror 1 repeats nothing while Hole 1 is suppressed. Mirror 2 repeats nothing while Hole 2 is suppressed". One sentence per seed. Pass.
- Window Duplicate: "Duplicated. Linear Pattern 2 and Mirror 1 copy repeat nothing while Hole 2 is suppressed". Pass.
- Window enable: "Linear Pattern 1 enabled. Linear Pattern 1 repeats nothing while Hole 1 is suppressed". Pass.

## Earlier rounds and item 5

- The earlier cells all passed in the focused run: creations, Duplicate, enabling, the mixed cell, the live caption.
- Gone from `refresh::tests` since `3dd33e4c`:
  - `every_act_that_can_leave_a_repeat_idle…` is now held by `commands_with_*`, `property_receipts`, `first_suppression_history_and_enabling…`.
  - `commands_that_add_remove_or_build_add_nothing` and `commands_that_select_or_look_add_nothing` are now held by `commands_with_*`.
  - `boxes_that_cannot_leave_a_repeat_idle_add_nothing` is now held by `property_receipts`.
  - `typed_fields_add_nothing` is now held by `field_receipts` and `every_shown_field_has_a_receipt_cell`.
  - The exact creation texts stay in `seed_off.rs`.

## Item 6: numbers and files

- Head volumes equal the tag program's on all five parts:
  - shaft 28279.78 on, 29374.939 off
  - flange 103329.314 on, 113745.579 off
  - link 20318.584 on, 21323.893 off
  - auto-add 64000 off, 63698.407 on
  - hole 63698.407 on, 64000 off
- The opened save and the switched save are byte-equal between head and tag: 10 of 10 `cmp`.
- Each switched file resaved by both programs: 20 of 20 equal.
- The tag and the head open each file the same, except the idle mark.
- auto-add's first save differs from its original in both programs alike.

## Item 7

- `round()` and `orders::take` call `notices::take`, which runs the changed `check_rows` on every take. So every test of the three status modules reaches the changed code.
- `refresh::tests::health_table` whole: 42 passed.
- `orders` (16 tests) and `meanings` (14) were not run: every test in both reaches the change, so there is no part of them to run alone.

## Runs (release, offline, 4 jobs / 4 threads)

| Run | Result | real / user / sys s |
|---|---|---|
| Focused (seed_off, notices, patterns, combine, recent, tests::sources, selection, history) | 178 passed, 1 ignored | 893.71 / 2908.12 / 472.56 |
| Probes | 6 passed, 5 failed (4 are finding 1, 1 was my own wrong assertion) | 20.23 / 43.62 / 6.56 |
| Table plus probes | 17 passed, 5 failed (the same 5) | 538.20 / 1343.80 / 278.25 |
| Rule-outs C, D, extra | 5 failed as intended | 28.18 / 30.59 / 5.76 |
| D with the token scan | 1 failed as intended | 0.29 / 0.06 / 0.10 |
| A | 4 failed as intended | 80.88 / 133.20 / 26.66 |
| A with the assertion | failed at the hand-over | 11.18 real |
| health_table whole | 42 passed | 4775.37 / 24203.64 / 2262.99 |
| Model `seed_off` | 13 passed | 331.13 / 566.57 / 11.68 |

The engineer's whole-app log supports its claim: 1127+2+5 = 1,134 passed, 4 ignored, 72 filtered (the three modules), head `147ebad7`.

## Probes not run

- orders and meanings.
- The demos, the volumes script, the whole app crate.
- Creations in the window: they were refused on these parts. The tests hold them.
- Finding 1 by hand in the window.
- Recent, recovery and Reload while a build runs.
- A worker crash with no edit.
- The edge commands, the sketch subcommands, and the unshown panel boxes and fields.
- The `SOLID_ORDERS_COST` count at both commits: my walk count is by reading the code.
- A rule-out of `00753e28`'s `read_tree` changes in `health_table.rs`.
- "Undo edit to Hole 1" after a Box 1 width edit was seen; it is model wording, not judged and not checked on the tag.

## State left

- Worktree `.worktrees/reviewA` is at `147ebad7` with `git status --short` empty. Nothing committed. The probe file was removed after a copy was kept.
- Every hidden app was ended with `quit` except one. When I stopped my own background loop with TaskStop, its app (pid 33447) ended with it; pgrep confirms it is gone.
- None of my processes are left.
- Logs and evidence are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAT/.
- N-258, named in the brief, is not in `DECISIONS.md` on `main` at `c93f9450`.
