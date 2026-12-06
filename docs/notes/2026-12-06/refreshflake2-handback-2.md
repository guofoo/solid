# `refreshflake2`: hand-back of the round on the handling of text and "Showing X" (received 10:24)

From the engineer of `refreshflake2` (worktree `.worktrees/v018`), after "go on" at 08:30
with four questions from the architect's reading of the diff (a to d) and a fifth from the
eleventh by-hand session (e), sent at 09:22.

**Can this be merged: Yes**

**Head:** `b0926087` on `refreshflake2`. `main` was merged cleanly at `e8efd078`, and not
merged again.

**Answers** ("as it stood" means before the repair on this branch):
- **(a) Name with ". "**: failed as it stood, 14 of 14 orders: "Boss. Left" was cut in two
  and "Right failed" was left on its own. Passes now.
- **(b) Two parts failing alike**: failed as it stood, 6 of 14 orders: both parts were
  named, but the de-duplication folded the second sentence (", and two 50 mm fillets…").
  Passes now.
- **(c) Receipt holding the part's words**: failed as it stood, 11 of 11 orders. In 4 the
  replace corrupted the receipt ("…12 features…") and the receipt guard panicked. The
  other 7 were the table reading the receipt's own words as a count; that was a fault in
  the test, and the check now skips the receipt.
- **(d) Stamp and order**: the stamp is removed. The state it missed was the
  sketch-editor filter and the failure and row contents. `failing_items` sorted rows by
  memory address; it now sorts by the new `Document::position`.
- **The repair for (a) to (c)**: each part's sentence is now carried as a value and joined
  once where the label is written. Nothing is split, de-duplicated or replaced as text.
- **(e) "Showing X"**: failed as it stood: box 22 faults in 11 orders, hinge 11 of 11,
  link 11 of 11. "Showing" was the name of the root's first input. It is now the last row
  of that history that built. Now: "Showing Box 1", "Showing Extrude 1", "Showing Hole
  3". Every round also checks that the shown row is not marked failed, waiting,
  suppressed or rolled back.

**Changed expectations:** the duplicate-sentence guard now checks each part's sentence on
its own. Round (b) compares the settled statuses without the Hole notice.

**Runs** (logs in the scratchpad under `refreshflake2/`):
- `run-tables2.log`: 20 rounds, 252 orders, 16 tests passed.
- `run-crate2.log`: 944 passed, 0 failed, 2 ignored, plus 0/2/5 passed in the other three
  test binaries.
- `run-model.log`: model 809 passed, 0 failed, at `d5d1fb1a`. **It overlapped the tables
  and crate runs**, which broke the one-heavy-run rule.
- `run-demos.log`: demos 11 passed, 0 did not.
- `run-window.log`: both reviewer files name both parts. The link reads "Sketch 2 and 6
  other features failed. Showing Hole 3".

**Repair out:** the counts above; S1 16 and 14 of 14, S2 14 and 14 of 14, both measured
at earlier heads.

**Left:**
- The Hole notice (review AD, finding 2).
- An edit with no receipt that clears every failure leaves the old sentence standing
  (seen in a test setup; not checked on the window).
- The "Nothing of X is shown" branch has no test.
- S1 and S2 were not removed again on this head to re-count.

## The architect's reading (10:27)

- All four of the questions from my reading of the diff were faults as the code stood,
  and the repair is the one asked for: the sentences are values to the end. That is the
  design this class needed from its first round; whether it is whole is the reviewer's
  to break.
- **For the reviewer (AD):** the two items the engineer lists as left are the first
  probes: a status that still names a failure after an edit that cleared it is a false
  sentence, and the branch with no test is the one a designer meets when a part's first
  feature fails. Then the two changed expectations (is each test as strong as it was),
  the eleventh session's two-part cases on the window, and what writing the label costs
  now that the stamp is gone, in counts.
- The trial merge with `main` conflicts in the changelog only (two sections added at
  one place): both kept at the merge.
