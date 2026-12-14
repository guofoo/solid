# finishtie1, the clause tests: hand-back of the engineer (Opus 5.5), 2026-12-14, asked at 08:32 and saved at 08:49 by the clock, head `db9e87f9`

Saved by the architect from the engineer's hand-back message, unchanged.

---

Each clause of the rule now has a test that fails when that clause alone is taken out. Only tests changed, every run passed, and the probes showed no fault in the rule. Commit `db9e87f9` on `aed920e3`; `git diff aed920e3..HEAD --stat` shows only `crates/model/tests/finish_ties.rs` and the test module of `finish_width.rs`.

**Tests**, expected names written by hand from the parts:
- **(a)**, `an_edge_picked_on_another_picks_run_keeps_its_own_place`, in `finish_ties.rs`: the reviewer's same-run case, in both orders.
- **(b)**, `of_two_edges_run_on_to_the_one_on_the_first_picks_run_is_named`, in `finish_ties.rs`. This one is mine: the reviewer's slot probe does not hold (b), because (c) gives the right piece the same place.
- **(b) on pieces**, `a_piece_on_a_picks_run_takes_that_picks_place`, in `finish_ties.rs`: the reviewer's slot probe.
- **(c)**, `a_piece_of_a_picked_curve_on_no_run_takes_that_picks_place`, in `finish_width.rs`'s tests.

**Each clause taken out alone** (engine `finish_width` tests and `finish_ties`):

| Clause out | Fails, on content | Rest |
|---|---|---|
| (a) | the (a) test (1 of 2 orders names Line 3 on top, not below) | engine 3/3, ties 5/6 |
| (b) | the (b) test (1 of 2 orders names the edge below, not on top) | engine 3/3, ties 5/6 |
| (c) | the (c) test (right piece's order is MAX, back edge named) | ties 6/6, engine 2/3 |

The slot test fails with none of them alone. The tree was restored and checked with `cmp` after each run.

**Runs on `db9e87f9`:**
- `finish_ties`: 6 passed, 10 s
- `refgone`: 32 passed, 421 s
- engine whole crate: 461 passed, 353 s

The tree is clean and nothing of mine is running.
