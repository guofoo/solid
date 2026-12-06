# `refreshflake2`: the settled status is made from the round's state, not from the last batch

To the engineer of `refreshflake`. Review AD (`review-ad-refreshflake.md`, read it whole
with the architect's call at its end) confirmed your three repairs in every order it took,
at the grain of one message, and found a fault beside them that `main` has: when two parts
fail in one edit and another answer is taken between their two histories, the settled
status names only the second part. `refreshflake` at `1163069b` merges as it is. This round
is on a branch of its own, `refreshflake2`, made for you from `1163069b` in your worktree,
and is for the next point release. Nothing of it is needed for the tag: do not hurry it.

## Rulings

**S1. The consequence of a round is a function of the round's state.** Today
`build_status` (`app/src/refresh.rs:95`) replaces the edit's whole consequence with the
notices of the batch just taken, so what the status settles on depends on how the answers
were cut into batches. The settled status after the receipt is made, at every take, from
what the window then holds for the present revision: the parts whose rows the tree marks
failed, each with its history (or, until a history covers it, its raw failure), and the
rows that wait. Every failing part is said once, in the tree's order of parts, never in
the order of arrival. A sentence about a part is replaced only by a later sentence about
that same part.

**S2. The wait summary is the part's.** `wait_summary` is one slot; a second failing
part overwrites it, the first part's count is then never refreshed, and
`record_failure` (`combine.rs:594`) can answer a waiting row of one part with another
part's summary (the review's step 5, suspected, not run: run it first). One summary per
failing part, with the tree's count for that part now. With S1 the sentence is made from
the state, so `one_wait_summary` no longer needs to find a sentence by its first and last
words: take that out if S1 makes it dead, and say so. Two causes in one part ("N features
wait for failed inputs") beside a summary: one count, said once.

**S3. The order tables go to the grain of one message.** The gate lets one message
through at a time (the reviewer's version of your gate and its module are in
`docs/notes/2026-12-06/review-ad-work/reviewer-harness.diff`: read it, take what serves,
write your own). The orders are generated from lists stated in the test, not seeded
picks: each order of the kinds taken whole (your five, and the sixth if it can happen);
each order of the kinds taken one message at a time in turn; and, for a round with more
than one history, every cut of the histories into takes with a message of each other
kind between. The rounds: your eight; two parts that fail in one edit (the bracket and a
box; two brackets); three parts; two parts where one is a first solid with rows that
wait (S2); a failing part that is not the one shown; a part with two causes. Each
asserts: the same settled status and tree in every order; every row the tree marks
failed, in any part, named once; nothing named that the tree does not mark; no count
that the tree does not show. The count of orders per round is in the hand-back.

**S4. What stands.** `holes6`'s receipt rule (the settled status begins with the receipt
of what the person did, N-116) and its 612-cell timing table, `delete4`'s tables, and
your own six tables: no expectation is changed unless you show that the old one depended
on the order of arrival, each listed with both sentences. The program takes its answers
as it does now when no gate is set. Making the consequence from the state at each take
must cost no solve and no build, and no walk of the document that the tree's own rows do
not already make: say what a take costs now and after, in counts.

**S5. Small, with it.** Your "edges open" round types a size into a state a person does
not reach that way (on the window, pressing a tree row closes Edges). Make the round as a
person reaches it, or take it out and say what it held. The notice "Hole 1: 4 of 4 holes
cut" after unrelated receipts is not yours here (listed for the words piece).

**S6. Done means** each table fails with its repair out (S1 out: the two-part rounds at
the one-message grain; S2 out: the round with a first solid beside another failing part),
shown by counts in the hand-back, and the window says both parts' failures for the
reviewer's two files (`review-ad-work/files-two-parts.solid`, `files-two-brackets.solid`,
copies) on the hidden window.

## Setup and rules

- Your worktree /Users/edwardtan/git/solid-new/.worktrees/v018 , on the branch
  `refreshflake2` (made for you at `1163069b`). You commit there, on that branch only.
  `refreshflake` is not touched again. Nothing is pushed; history is never rewritten.
- A file you add under a folder that a recorded corpus covers
  (`crates/model/tests/opens_as_main.rs`, `FOLDERS`) breaks that record: add none there.
- Runs before you hand back, one at a time, in the foreground of your own turn: your
  tables with each repair in and out; the app's whole test crate (every binary, with
  `cargo test --release --offline -p solid --no-fail-fast`); the demos that fail a
  feature (`tools/gate/demos.sh demos/<each>`: grep for "failed" under `demos/`). The
  whole suite and every demo are mine, on the merged tree.
- **A release check will run on this machine in the next hours and runs alone.** When I
  send "stand still", finish the command you are in, start no build, test, demo or app
  until I send "go on", and answer in one line. Reading and writing code is fine
  meanwhile.
- Every rule of your first brief stands: offline builds with `CARGO_BUILD_JOBS=6`; the
  machine is shared with four other workers; never `patch` (`git apply`), nor `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip`; the binary only in the hidden `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=... SOLID_LOCK_DIR=... <binary> --remote <a copy of a file>` form (it has
  no `--help`: any other form opens a real window), ended only with `solid-remote N
  quit`; never kill, pkill or TaskStop a running app; never Save a document with no path;
  no network, no installs, no new crates; nothing edited in the shared checkout or under
  `docs/notes/`; a test waits for what it can observe, never for the clock; times from
  `date`; honest reporting.

## What to hand back

By your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"**: the commits; S1 as built (where the consequence is made, what a take costs in
counts); S2 (was the suspected fault real: the two sentences); S3 (rounds, orders per
round, runs); the counts with each repair out; every changed expectation with both
sentences; the window's sentences for the two files; the runs with counts; what you did
not run.
