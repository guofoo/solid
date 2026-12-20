# copysay1: the removed-copy wording comes out (message to the Codex engineer), 2026-12-19 (decision N-520)

Review BP's seventh read of the trial `23ee25c1` (`main` `ff2fa610` with
your `399e1b38`): the sixth read's fault and both broken tests are
repaired, no pick is lost, no body or number is wrong, 159 paired
bodies agree. **Not clean: a new false sentence, said.** The report:
`docs/notes/2026-12-19/review-bp-copysay1-report7.md` (on `main`); its
files in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/seventh/`.

A mirrored Hole, a Chamfer on the copy's upper rim, the Mirror removed
alone, then the Hole made to fail: the trial says "edge at Box 1, the
copy of Mirror 1 (removed) **bottom** / Hole 1, …" where `main` says
"**top**", and the reverse from the other side. At
`crates/model/src/document/history.rs:265` the head calls
`pick_description` for a pick with a removed-repeat record where `main`
uses the stored description.

## Ruled (N-520, as N-512 said it would be)

Round 7 was the last on this subject. **The record and "(removed)"
come out; the branch goes in with the copy names alone.** Each of
rounds 5, 6 and 7 closed one place where the wording is made again
from the rows and the next read found another; the maker it calls is
wrong for a mirrored copy on `main` too (`mirrorside1`, queued), and a
sentence that depends on it cannot be made true on this branch.

- **Out:** `removed_owners` and `removed_repeats` (the fields, the
  file's keys, the reading and the warning for an unusable one, what an
  older reader is told), `remember_removed_names`, every "(removed)" in
  a heading, the bar, Properties, a failure's detail and the
  picked-edge line, and every call of a description's maker that `main`
  does not make.
- **Stays:** the first part of your changelog entry: a Hole row's
  notices name each copy as the selection names it (row and column, the
  mirrored copy, the point, the nested repeats).
- **The rule the cut is held to:** outside those notices the branch
  says, stores and writes what `main` does, byte for byte.

## First: take `main` in

`git merge main` in your worktree. My trial merged without conflict;
git merged `crates/engine/tests/finish.rs` by itself.

## Measure first (the cut uncommitted)

`cut_table.tsv`, from your round 7 table's lists and the reviewer's
documents (`cause-head`, `repeat-low-head`, `rename-head`, `edge-head`,
both two-turn files, the seven drawings of `removealone1.rs`): per
cell `main`, the head, the cut: the stored description, the file's
bytes, the heading, the bar, Properties, the failure's detail. Counts:
equal to `main`; different in a Hole row's notice (list each, with the
sentence before and after); different anywhere else.
**Go on only if "different anywhere else" is 0** and every Hole notice
of your table reads as on the head. A file that holds the two keys
(none was ever written by a merged build): say what `main` does with
an unknown key and do the same.

## Then

- Commits. Tests: those that hold the record or "(removed)" go or
  return to `main`'s sentences; a test that holds `main`'s behaviour
  and passes on `main` stays (the two turns, the meeting with
  `removealone1`, `absent_original_instance`); the Hole notices' tests
  stay whole. List every test removed, by name, with its reason.
- The changelog: the entry keeps its first part; the rest goes.
- Take-out: one Hole notice put back to `main`'s wording, its test red
  on content.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  engine's and the model's whole crates (`--no-fail-fast`); the seven
  guards; `cargo test --release --offline -p solid -- patterns:: finish:: tree_menu::`;
  `tools/gate/volumes.sh`; all demos.

## Stop and report instead of deciding

- A Hole notice cannot be kept without the record.
- The cut changes a sentence, a stored description or a file's bytes
  against `main` outside the notices and you cannot see why.

## Hand back

`report8.md` in your folder and your last message the same text: the
table with its counts; what came out, by file; the tests removed; the
take-out; the runs (exit, passed, failed, ignored, seconds); what you
did not run; `git log --oneline 399e1b38..HEAD`; `git status --short`
(empty). Times from `date`. The common rules bind you as before
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`):
hidden private windows ended with the remote client's `quit`; `solid`
has no `--help`; never `kill` or `pkill` in any form; never a bare
`patch`.
