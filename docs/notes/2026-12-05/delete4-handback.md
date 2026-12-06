# delete4: the hand-back (Claude engineer, 15:17 to 17:25), with the architect's reading

Received 17:25. Head `1fbebf02`, branch `delete4`, worktree `.worktrees/v018`. The brief: `delete4-brief.md`.

## The hand-back, as sent

Can this be merged: Yes. Every test and every demo passed, and each repair's test fails when the repair is taken out. Two exceptions are below. Commit 1fbebf02 on delete4. Merging main brought in notes only.

**Findings: what really happens**
- F6: Hole 2 is measured from the free end, which Revolve 1 makes. The plan assumed any row under it might make that end. The receipt was then replaced by a re-announced notice, "Cut 1: The cut removes no material".
- F5: the mark is lost only after the failed Hole 1 is selected (that builds Rib 1 as a repair input) and then another row. Rib 1's failure was also posted over Hole 1's own words.
- F17: "Hole 2 stays" named the Cut's stock.
- F4: as reported.

**Rulings and the functions that hold them**
1. `plan_deletion_measured` and `measured_end_rows`
2. `lost_curve_repairs` and `lost_curve_order`
3. `State::current_failure`, the resync in `next_job`, and `install_history`'s silence for repair inputs
4. the `delete_rows` and `delete_planned` receipts, and `receipt_status`
5. the count `pairs*ENTRIES*POSITIONS+OWNERS` = 319

**Designer parts**
- Bushing: Fillet 1 goes without a question, "Removed Fillet 1", 48974.71. The groove asks "Delete Cut 1 together with Revolve 2 and Sketch 2?" [Delete 3].
- Plate: [Delete 6 | Delete Union 1 only]; both give 35280. "Only" gives "Removed Union 1 with its tool Extrude 2, Sketch 2", and Hole 1 says "…click the lost curve, then press Delete to remove it". Deleting the lost curves gives 34940.708.
- Loft: "Deleted 3 rows: Part 2 (Loft 1), Sketch 3 and Sketch 4".

**Table:** 319 cells, 186 built, 0 faults. "Only" is withheld in 76 of them, each time because a feature or a repeat stands on the row (37 say "Cut 1 is built on it").

**Repairs taken out**
- Each of these makes its own test in `delete_designer_parts` fail: measured ends, the finish rule, "only", the repair words, Loft naming, pick_names, and the receipt.
- With "only" out, 29 table cells fail. The receipt also fails the app's bushing test.
- install_history's silence fails the failed-mark table.
- **Exception:** the resync and `current_failure` each hold the mark alone. The table fails only with both taken out (18 faults).

**Runs:** model and engine suites passed, app 908 tests passed, demos 34 of 34.

**Changed expectations**
- "replace or release" becomes `is_lost_curve()`.
- "Release Reference" becomes "Delete" (plane sketch).
- Seven questions gain "X cannot go alone: …".
- delete_references:213: None becomes "Delete Cut 1 only".
- "Deleted Box 1 / Cylinder 1" becomes "Deleted Part N (…)".
- "Fillet 1 is the part's last feature now" is dropped.

**Left**
- These are listed as known problems in the changelog: the cautious sentence shown before the exact build, the Hole's Use Pick, and Undo's status.
- **Exception:** the final Edit Sketch words were not replayed on the window.

**Window files touched:** combine.rs, combine/tree.rs, commands.rs, commands/repair.rs, delete_question.rs, features.rs, fields.rs, history.rs, refresh.rs, replies.rs, selection.rs.

## The architect's reading

- It does not merge into `main` as it stands: `crates/engine/src/exact.rs` conflicts
  with `fillet2`, merged at 17:25 as the hand-back came. And it meets `holes6` (head
  `2986d65f`, not yet handed back) in `app/src/combine/tree.rs`, `app/src/refresh.rs`
  and `app/src/replies.rs`: the status after a command, which is both branches'
  subject (N-116's receipt; this branch's ruling 4).
- So its review waits: after `holes6` is on `main`, this engineer takes `main` in once,
  resolves the four files with both sides' tables kept, and the reviewer reads that
  head. A review now would be of code that the merge then changes.
- It does not hold the tag of v0.34.1 (rule 1): if the tag is given first, it is the
  next point release's.
- For its reviewer: two guards each hold the failed mark alone (the table fails only
  with both out): one of them is unheld, or redundant; and the last Edit Sketch words
  were not replayed on the window.
