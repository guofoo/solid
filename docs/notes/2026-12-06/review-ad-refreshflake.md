Not Clean: two parts that fail in one round. If the window takes the two parts' histories in different takes (another answer between them), the settled status names only the second part. The first part's row still reads "(failed)". Branch and `main` both have it. The branch's own six rounds and repairs held everywhere I took them.

# Review AD: `refreshflake` at `1163069b` (read-only)

Reviewer AD, 2026-12-06 03:52 to about 04:55 (times from `date`). Worktree
`/Users/edwardtan/git/solid-new/.worktrees/audit` detached at `1163069b520fb95f5115958c2719ba14beac8243`.
Private copy: `reviewAD/copy` (`git archive 1163069b`, its own target, `mp` symlinked beside it). In
that copy I added: environment switches that take each repair out (`AD_NO_R1`, `AD_NO_R2`,
`AD_NO_R3`, and `AD_R2_ERR_ONLY`, which keeps the skip for Err answers only); a gate that lets one
message of a kind through at a time (`AnswerGate::single`, `ad_release_one`, `ad_waiting`); and
the module `app/src/refresh/tests/orders/ad.rs`. Nothing was edited or committed in any checkout.

## Findings, worst first

1. **Two parts fail in one round: the first part's failure is not said, depending on order.**
   - Kind: status hides a failure. It breaks the branch's own invariant C1 in an order its
     table does not take.
   - CONFIRMED in the test harness (6 of 6 one-message orders). Not reproduced on the hidden
     window (1 run each of two files, on each build).
   - **`main` has it too**: the same case with R1, R2 and R3 all out, which is `main`'s product
     code on this path, failed 3 of 3 one-message orders. The branch does not make it worse.
   - Steps: open the bracket. Add a second part (Box 1 with Fillet 2, 1 mm) and let it settle.
     In one edit, set Fillet 2 to 50 and Chamfer 1 to 15.
   - Order of answers (D display, N nested, H history; one letter per take):
     `D N N N N N N N D N N D N N N H N H H N N N N N`. Part 1's history is taken, then a nested
     answer, then Part 2's history.
   - Settled in the engineer's five orders: "Size 15 mm. Chamfer 1 failed and is left out. Every
     other feature of Part 1 is built. Fillet 2 failed. The face of Box 1 is 20 mm wide beside
     this edge. Two 50 mm fillets need 100 mm. Showing Box 1".
   - Settled in the one-message orders: "Size 15 mm. Fillet 2 failed. The face of Box 1 is 20 mm
     wide beside this edge. Two 50 mm fillets need 100 mm. Showing Box 1".
   - The tree is the same in both: "Chamfer 1 (failed)" and "Fillet 2 (failed)".
   - Cause, from reading: `build_status` (`refresh.rs:95`) replaces the edit's whole consequence
     with each batch's notices (`edit.consequence = new_build_detail(...)`). The histories of a
     request are built one after another in one task and each is sent as it is done
     (`combine.rs:735-744`). A batch that holds only Part 2's history therefore overwrites
     Part 1's sentence. The engineer's gate releases a whole kind at once, so it never splits two
     histories across takes.
   - On the window both histories came in one take (the two-parts file, and two brackets made
     with Duplicate). Both sentences were shown, on the branch and on `main`. It looks as if
     the window is woken only when the history task ends, so a split needs another answer
     (nested) to wake it between the two sends. That is the order the harness took. Not shown
     on the window.
   - Holds the merge? It is of the kind the brief calls not Clean (a failure hidden). But `main`
     has it and the branch neither brings it nor claims it beyond "every order". The
     architect's call. It belongs with C1's table: the table should split a kind at the grain
     of one message.

2. **Small, words: an unchanged Hole's notice is added to unrelated receipts.**
   - Kind: words. CONFIRMED on the window, branch and `main`.
   - Examples: "Undo edit to Chamfer 1. Selected Fillet 1. Hole 1: 4 of 4 holes cut", "Renamed
     to 15. Hole 1: 4 of 4 holes cut", and in the harness "Radius 50 mm. Hole 1: 4 of 4 holes
     cut" (a rolled-back Fillet resized).
   - It is true, not news. Not this branch's.

3. **Small, test: the engineer's "edges open" round types a size into a state a person cannot
   reach that way.**
   - CONFIRMED on the branch's window. On the window, pressing the Chamfer 1 row with Fillet 1's
     Edges open closes the tool: "Selected Chamfer 1. Fillet 1 kept its edges. Edges cancelled".
   - The test sets the size through `apply_field` with the tool still open. So its settled
     status (no receipt, the tool's line replaced) is not what the window shows. On the window
     a typed size gets "Size 15 mm. Chamfer 1 failed and is left out. Every other feature of
     Part 1 is built".
   - The engineer's note, "with Edit Edges open, a typed size's receipt is replaced by the
     tool's own line", could not be replayed by hand on either build. I did not try `main`'s
     window for it.

Nothing else I ran broke the invariant.

## Step 1: each repair out (private copy, one build, switches)

Log: `reviewAD/step1.log`. The engineer's six order tables:

| Out | Tables that fail | Which |
| --- | --- | --- |
| none | 0 of 6 | |
| R1 | 2 | rolled_back_above..., two_failures_one_above_and_one_below... |
| R2 | 4 | two_failures..., rolled_back_above..., the_part_not_rolled_back..., an_input_shown_as_a_part_of_its_own... |
| R3 | 2 | a_first_solid_that_cannot_build_in_every_order, the_status_counts_the_waiting_rows_in_every_order |

My counts: 2, 4, 2, the same as the engineer's. With all three out, the engineer's order
`[[Display], [Nested, History]]` on the two-parts round settles on "Size 15 mm. Sketch 4 failed.
1 other feature failed. Chamfer 1 failed and is left out. ...". That is R2's fault on `main`.

## Step 2: orders

**What the gate can do.** A round has three kinds of answer: display (a preview and a final, per
body batch), nested (several messages, preview and final), and history (one message per failed
root requested, plus the repair-preview Built). A history is asked for only after a failed
display answer has been taken. Within one take the window reads, in fixed order: display, the
repair preview, histories, nested.

**How many orders there are.** The number of orders is the number of interleavings of the
messages under those constraints. In the bracket's rounds that is about 15 to 25 messages:
1 to 3 display, 10 to 14 nested, 2 to 4 history and previews. So there are thousands of
interleavings. Most collapse to the same window state.

**The engineer's five orders take each kind whole**: D N H, D H N, N D H, D+N H, D N+H. They
never put one answer of a kind between two of another. They never split two histories, or a
preview and its final, across takes.

**My orders: one message per take**, the kind chosen by a seeded pick among the kinds with a
message waiting. That covers:
- a nested answer between the display preview and its final, for example `N D N N N N N N N N D H H ...`;
- a history between two nested answers (`... H N H ...`);
- a display final before the rest of its kin's nested previews;
- two histories (or a history and its preview) in different takes.

Each trace is logged.

**Run 1**: the engineer's 8 rounds (their six tables; the first-solid and satellite tables hold
two rounds each). Each round got the 5 engineer orders plus 8 one-message seeds: 104 runs,
**0 faults**. In each round the settled status and tree were equal across all 13 runs, every
failed row was named once, and no sample blamed a row that does not fail. Log:
`reviewAD/step2-engineers-rounds.log`, 270 s.

Settled sentences:
- rolled back: "Size 15 mm. Chamfer 1 failed and is left out. Every other feature before Cut 1 is built";
- not rolled back: "... Every other feature of Part 1 is built";
- edges open (harness): "Chamfer 1 failed and is left out. Every other feature of Part 1 is built";
- two, rolled back: the same as rolled back, with Fillet 1 "(rolled back)";
- first solid (both rounds): "Extrude 1 failed. 12 features wait for it";
- satellite on a face: "... 14 features wait for it".

## Step 3: rounds the engineer did not write

Each round got the 5 engineer orders plus 6 one-message seeds; the Undo rounds got 6 seeds.
Log: `reviewAD/step3-new-rounds.log`, 529 s.

| Round | Runs | Result |
| --- | --- | --- |
| Rolled back at Cut 1, only the rolled-back Fillet 1 set to 50 | 11 | 0 faults. Nothing named, no row failed. Settles on "Radius 50 mm. Hole 1: 4 of 4 holes cut" (finding 2) |
| A second part also fails (Box 1 with Fillet 2 at 50, Chamfer 1 at 15) | 11 | **12 faults** (finding 1): 6 seeds lose Chamfer 1 and settle differently |
| Under a Mirror: box, Fillet 1 at 50, Hole, Mirror, Chamfer | 11 | 0 faults. "Radius 50 mm. Fillet 1 failed and is left out. Every other feature of Part 1 is built"; Mirror 1 has no count |
| Under a Mirror: the last Chamfer at 40 | 11 | 0 faults. "Size 40 mm. Chamfer 1 failed. The triangle model could not verify the 40 mm chamfer. Showing Mirror 1" |
| Rolled back, Undo after the first take | 6 | 0 faults. "Undo edit to Chamfer 1. Selected Hole 1. Hole 1: 4 of 4 holes cut", nothing failed |
| Rolled back, Undo after the second take | 6 | 0 faults (the same) |
| Not rolled back, Undo after the second take | 6 | 0 faults. "Undo edit to Chamfer 1. Nothing selected. Hole 1: 4 of 4 holes cut" |

Not run:
- Two failing features both built ("below the bar", rolled back): the bracket has one Chamfer
  before Cut 1, and I found no second feature there that fails on a typed size in the time.
- A Pattern instead of a Mirror (the counts in a repeat's row).
- Edit Sketch open while the round runs.
- A case I wrote for both inputs of Cut 1 failing (`ad_two_shown_inputs_fail`): its premise was
  wrong. Rolled back at Cut 1, Extrude 3 is "(rolled back)", not shown.

## Step 4: the line that skips a nested answer (`replies.rs:175`)

Reading:
- On `main`, `accept_measure` (`combine.rs:868`) already returns at once for a row the history
  has. So an Ok answer for such a row never stored a measure, a frame or a support there, and
  never cleared a failure.
- What the new skip removes for an Ok answer is only:
  - `checked.push(id)`: the row's combination notice from this answer;
  - `refresh_sketches` / `refresh_face_placement` when the answer carried a new sketch frame.
    On `main` that call redrew with the frames already held, because the new frame was not
    stored.
- `nested_builds.finish(id)` runs before the skip, so pending ends.
- A row the history has cannot read "(checking)": `input_being_built` and
  `checking_input_history` both return false for it.
- A failed mark after a repair: the history is removed, and the marks resynced, when its root's
  recipe changes (`next_job`, `combine.rs:674`). That is at the edit, before any answer.

Run:
- Every one-message order above ends with no row "(checking)". The harness requires it to call
  the round over, so a row left so would have hung the run.
- After Undo between answers, nothing reads failed (3 rounds, 18 runs).

I found no order in which an Ok answer's loss shows. I did not run the comparison of the full
skip against the Err-only skip (`AD_R2_ERR_ONLY`), and did not try a sketch on a face of a
failing part being moved, so a stale frame is not excluded by running.

## Step 5: `one_wait_summary`, which finds R3's sentence by its first and last words

**What else matches.** It looks for "{failed}. " ... "features wait for it" / "feature waits for
it". `build_failure_status` (`combine.rs:563-573`) produces "{first} failed. N features wait for
it" when there is one cause. That is the same shape on purpose, and collapsing it is right.

**Shapes it does not match.**
- With two causes it produces "... N features wait for failed inputs". That is not matched, so
  it can stand beside the summary in one batch with a second count. Not run.
- A feature named "Boss." or "A. B": the prefix is the exact failed text, so it still matches
  only its own part's sentence.
- Two features in different parts with the same name, if Rename allows that, would let one
  part's summary be taken for the other's and dropped. Not checked whether names can repeat.
  SUSPECTED only.

**Two parts that fail in one batch.**
- `wait_summary` is one slot. The second part's install overwrites it. `one_wait_summary` then
  collapses only sentences with the second part's prefix, so **the first part's summary is
  kept**, with its count from its install, and that count is not refreshed later (`main` the
  same).
- `record_failure` (`combine.rs:594`) answers a waiting row of either part with the slot's
  summary. A waiting row of part A answered after part B's history is therefore said as B's
  summary. SUSPECTED, not run, `main` the same.

## Step 6: the hidden window

Branch build: `.worktrees/audit/target/release/solid` at `1163069b`. `main`: the frozen
`main-bin-bc746045`. File: a copy of `docs/notes/2026-12-03/by-hand-7/bracket.solid` per run.
Driver: `reviewAD/probes/p6.py`. Logs: `reviewAD/w-*.log`.

**Rolled back at Cut 1, Chamfer 1 typed 15:**
- Branch: "Size 15 mm" -> "Size 15 mm. Chamfer 1 could not be built: The face of Extrude 1 is
  10 mm wide beside this edge. A 15 mm chamfer needs 15 mm." -> settles on "Size 15 mm. Chamfer
  1 failed and is left out. Every other feature before Cut 1 is built".
  - That last sentence is true at that moment: Plane 1 ... Sketch 3 are built, and Hole 1 reads
    "(4 of 4 cut)".
  - Tree: "Chamfer 1 (failed)"; Cut 1, Extrude 3, Sketch 4 and Fillet 1 "(rolled back)".
- `main` settles on the nested answer's "Size 15 mm. Chamfer 1 could not be built: ...". It
  names the failure in this run; the missing sentence was order-dependent.
- Properties of the failed row (both builds): "Selected Chamfer 1. The face of Extrude 1 is
  10 mm wide beside this edge. A 15 mm chamfer needs 15 mm.", "100 x 65 x 50 mm, volume
  98704 mm3" (the row without the chamfer; 98654 when built), and the reason.
- Roll Forward (both builds): "Rolled forward to the whole part" -> "Chamfer 1 failed. The
  features after it are being checked" -> "Chamfer 1 failed and is left out. Every other feature
  of Part 1 is built".
- Undo (both): "Undo edit to Chamfer 1. Selected Fillet 1. Hole 1: 4 of 4 holes cut". Nothing
  failed. A second Undo: "Nothing to undo".

**Not rolled back** (branch; `main` not run, see below): "Size 15 mm" -> "... Chamfer 1 could not
be built: ... Press Use Pick, ..." -> "Size 15 mm. Chamfer 1 failed and is left out. Every other
feature of Part 1 is built". The failure is said once in the settled status (`delete4`'s
finding stays repaired). Undo: nothing failed.

**Edit Edges:** see finding 3. On the branch, pressing a row closes the tool, so the note could
not be replayed.

**Two parts that fail, opened as files:**
- Bracket plus box: on both builds the settled status names both: "Opened bracket.solid. Chamfer
  1 failed and is left out. Every other feature of Part 1 is built. Fillet 2 failed. ...".
- Two brackets: on both builds "... Chamfer 1 failed and is left out. Every other feature of
  Part 1 is built. Chamfer 2 failed and is left out. Every other feature of Part 2 is built".
- One run each, so finding 1 is not reproduced on the window.

Every app I started was stopped with `solid-remote N quit` and checked gone with pgrep. One
probe stuck waiting for a button named "Edit Edges" (the button is "Edges"). I quit its app
first, then stopped my driver script. I touched no other `solid` process.

## Step 7: what stood before

- The branch's six order tables on the worktree binary: 6 of 6 passed, 34 s
  (`reviewAD/run-orders-head.log`).
- The app's test crate once, the unit-test binary on the worktree at `1163069b`, 04:27 to
  04:45: **932 passed, 0 failed, 2 ignored** (934 in that binary; the engineer's 939 likely
  counts the integration binaries too). Log: `reviewAD/run-app-crate.log`.
- `refresh::tests` alone five times: not run (time).

## Not run, and why

- `refresh::tests` five times: time.
- `main`'s window for the not-rolled-back and Edit Edges scenarios: the driver loop was stopped
  when the Edges probe stuck, and time was short. The rolled-back scenario and both two-part
  files did run on `main`.
- The Err-only comparison for step 4, a sketch frame moved on a failing part, a Pattern, Edit
  Sketch open, two built failures when rolled back: time, or no such feature in the bracket.
- Review AA's probes and `delete4`'s four findings replayed on the window: only the "said
  once" one, through the not-rolled-back scenario.
- The integration test binaries of the crate (sketch_latency, sketch_parity, step_exchange):
  only the unit-test binary was run.

---

## The architect's reading and call (received 04:45; written 04:48)

- **What the review confirms of the branch:** each of its three repairs fails the tables
  the engineer said when taken out (2, 4, 2); the engineer's 8 rounds hold in 13 orders
  each, 8 of them at the grain of one message (104 runs, 0 faults); six rounds of the
  reviewer's own hold (51 runs); no order was found in which the skipped Ok answer loses
  anything (on `main` it was already dropped one step later); on the window the new
  sentence "Every other feature before Cut 1 is built" is true when said. No loss of
  work, no wrong part, no wrong number.
- **What it found is `main`'s, and it is in the harness only:** when two parts fail in
  one edit and another answer is taken between their two histories, the settled status
  names only the second part (the tree marks both). `build_status` (`refresh.rs:95`)
  replaces the edit's whole consequence with each batch's notices. On the window the two
  histories came in one take on both builds (one run each of two files): not seen
  there. With the three repairs out the same case fails 3 of 3.
- **My call: `refreshflake` at `1163069b` merges as it is, into v0.34.1, with its claim
  said exactly; the two-part round is the next round, on a branch of its own.**
  - By N-101 a review is clean when it confirms no loss of work and no wrong part or
    number: this one does. By N-125 and N-128 a status that leaves a failure unsaid while
    the tree marks it does not hold a tag (that is how the fault this branch repairs was
    treated), and a fault the branch did not bring is listed and leads the next batch.
  - What merging buys now: the three refresh tests no longer depend on the order of two
    answers, so the release check does not carry a test that a busy machine can turn
    red.
  - The claim, as the changelog will say it: *with one part failing*, the settled status
    is the same in whatever order the answers arrive. Two parts failing in one edit is
    listed under known problems with the reviewer's order, "not seen on the window".
  - My brief called a hidden failure "not Clean" for this review; that was the right
    thing to ask a reviewer of a status repair to look for, and it found one. It is not
    the test N-101 sets for a merge.
- **The next round, `refreshflake2`** (the same engineer; a branch from `1163069b`;
  for v0.34.2): the settled consequence is made from the round's state, not from the last
  batch; the wait summary is kept per part (one slot today: finding in step 5, a waiting
  row of one part can be answered with another part's summary); the order tables go to
  the grain of one message (the reviewer's gate and module are kept in
  `review-ad-work/reviewer-harness.diff`); the "edges open" round is made as a person
  reaches it. Brief: `refreshflake2-brief.md`.
- **Listed, small:** "Hole 1: 4 of 4 holes cut" after unrelated receipts (true, not
  news; both builds; the words piece). Not run by the review: `refresh::tests` five
  times; the crate's three integration binaries (the merged-tree check runs them).
