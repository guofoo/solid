# finishtie1: the reviewer's three tests, before the merge (to the engineer), 2026-12-14

Review BD's second read of `aed920e3` is clean by N-101
(`docs/notes/2026-12-14/review-bd-finishtie1-second-read-report.md`). The branch merges as
it is but for one thing the reviewer showed: **clause (a) of the rule is held by no test
on the branch.** With (a) alone taken out (`review-bd-evidence/second/without-a.diff`: the
run clause first, then the piece clause), your three tests in `finish_ties.rs` stay green,
because in each of them every pick stands alone on its own run. The fault you repaired
needed more than (a)'s removal to come back; a later hand could take (a) out and see
nothing fail. By the house rule a repair is done when its test fails with the repair
taken out, clause by clause.

The reviewer wrote the probes. They are in
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-bd-evidence/second/`
(`bd_chain.rs`, `split.rs`, with `no-a-chain.log`, `trace.log`); the whole folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/second/`.
A short, test-only round on the same branch and worktree, same rules:

1. **(a)**: `bd_same_chain_separated_by_another_pick` (two picks on one run with a pick of
   another run between them; gaps 6, 5 and 5 mm; the second pick is named, in both
   orders), into `crates/model/tests/finish_ties.rs` in that file's manner, the expected
   name written by hand from the part.
2. **(b) on pieces**: `bd_through_slot` (an edge cut in two by a slot; both pieces take the
   pick's place; the narrower piece beats a later tied pick), the same.
3. **(c)**: `bd_split_curve_fallback` from `split.rs` (a piece outside the pick's run
   takes its curve's pick), as a unit test beside `finish_width.rs`'s own tests, where the
   reviewer ran it.
4. **The table of clauses**: each of (a), (b), (c) taken out alone, and for each the tests
   that fail, on content. A clause whose removal fails nothing gets a test or is said to
   be unreachable, with the reason.

Nothing but tests changes: `git diff aed920e3..HEAD --stat` shows only
`crates/model/tests/finish_ties.rs` and the test module of `finish_width.rs`. If a probe
shows a fault in the rule itself, stop and say so; do not change the rule in this round.

Runs: `finish_ties`, `refgone`, the engine's tests of `finish_width` (the engine's whole
crate if you touch its test module: about six minutes). The model's whole crate was run by
the reviewer at `aed920e3` (882 passed) and is not run again for tests added to one file.

Hand back in at most 200 words: the commit; the three tests and where each is; the table
of clauses with counts; the runs; the tree clean and nothing of yours running.
