# `refreshflake`: the cause of the first test is in the program (02:21)

## The engineer's message, as received

refreshflake (ruling C): the cause of rolled_back_the_chamfer_alone_reads_failed is in the program, not the test. Stopping before any repair, as ruled.

Counts so far, unchanged binary, one process at a time under taskpolicy -b: rolled_back 0/50 failed, a_first_solid 0/50, the_designers 0/50. The forced-slow run alone does not make it fail.

Shown instead by a run that only delays when the test thread takes answers (the window not being served for a moment, as on a busy machine). No product code changed, only env-gated trace lines. Rolled back at Cut 1, Chamfer 1 set to 15. The displayed body is Hole 1 (id 9), which stands on Chamfer 1 (14).
1. The display worker's final answer for 9 is Err. History of 9 is requested. Status "Size 15 mm".
2. Passing order: the nested worker's own Err for 14 is taken first. build_failure_status says "Chamfer 1 could not be built: ...". Then the history answer for 9 comes, and install_history says nothing.
3. Failing order: the history answer for 9 is taken first. install_history records 14 as failed but returns None, because root 9 has a parent (history.rs:143, delete4 ruling 3: "its failures are the part's, already said"). The part, Fillet 1, is rolled back, so it is never built and never said. The history row for 14 then makes accept_measure return None (combine.rs:868), and the next nested job leaves 14 out. Nothing ever names Chamfer 1.
4. The round settles there: status "Size 15 mm", tree "Chamfer 1 (failed)". This matches review AA's failure at tests.rs:219.

On a slow machine a person who rolls back and types a size that fails a feature below the rollback point is not told in the status; only the tree row says so. Whether the warning shows depends on which worker answers first.

Logs: order-of-events.txt (passing beside failing; kept here as `refreshflake-order-of-events.txt`).

Repair I propose, waiting for your word because it meets N-116's receipt rule: install_history speaks for a root that has a parent when that root is the displayed rollback stock, or more generally when no build of the part's own root is in this round to say it. That is one sentence (the part's summary) after the receipt "Size 15 mm". The test is a deterministic one that takes the history answer before the nested one; it fails with the repair out. Meanwhile I am going on with the other two tests: the_designers asserts it saw an intermediate "Hole 1 (checking)" row, which is a test on the clock. a_first_solid: cause not yet shown.

## The architect's ruling (decision N-128)

- **C1, the invariant:** what the settled status says does not depend on which answer
  arrived first: every row the tree marks "(failed)" in the displayed part is named by
  the notice after the receipt, once. Held by a test that takes a round's answers in
  every order, for: rolled back above a failing feature; the same not rolled back (said
  once, not twice: delete4's finding stays repaired); a tool showing an input as a part
  of its own; two failures, one above and one below the bar.
- **C2:** the proposed repair is accepted on that condition; `publish_build_notices` stays
  the one writer.
- **C3:** the "Hole 1 (checking)" assertion is made deterministic by the same harness or
  dropped. **C4:** the third test's cause is shown the same way.
- **C5:** it joins v0.34.1 if Clean by the time `seedoff` and `through1` are merged; it
  does not hold the tag by itself.
- **My reading in N-125 was wrong:** "delete4's change is not reached in that test". It is
  the cause. And my hypothesis in the brief (the test stops too early) was wrong too; the
  brief said to show it by running, and running showed it.
