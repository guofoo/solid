# Review AT: the branch `seed1` after its fourth round, read by an engineer who wrote none of it

From the architect, 2026-12-12. You are a reviewer on a 3D CAD application in Rust (the
project is at /Users/edwardtan/git/solid-new). The round you read was written by an engineer
of another kind than you (a Codex agent); you start without its context, and that is the
point. You change nothing in the repository: findings only.

## What the branch is

`seed1`, a repair for v0.34.4. A Pattern or a Mirror whose seed feature is switched off
(suppressed) repeats nothing. The branch makes its row say why: a typed mark in the tree
that names the row that is off (`Mark::Idle(_)`, `app/src/combine/tree.rs`; the model's
`Document::repeats_nothing_for`), one sentence in its panel, and **one rule for receipts:
the receipt of any edit names the repeats that are idle after it and were not before it,
whatever the edit was**. It is not a failure, and nothing else changes: no volume, no saved
byte.

Three rounds by one engineer and two reads by a reviewer left one class open, the
receipt's (the sentence said late, or not at all, after some act nobody had listed), so the
fourth round went to a fresh engineer (decision N-255). Its five commits
(`git log --oneline 3dd33e4c..147ebad7`):
- `3c911308` **A**: the set compared and kept is taken in `App::show_tree`, where the rows
  are handed to the window (`app/src/refresh.rs`, the one call of `set_rows`), after the
  selection's upkeep and the build's preparation; a test-only assertion there holds that
  the idle marks shown are the set kept.
- `2eb8043e` **an extra the engineer found itself**: with the Pattern off, narrowing the
  Box made the Hole fail, a Mirror read "(checking)" for a while and its idle mark came
  back, and the sentence of an earlier edit was said again. The edit's receipt now keeps
  the set as it was at its first change of marks and is recomputed against that.
- `a20c7dec` **B**: the generated table (`app/src/refresh/tests/seed_off/table.rs`): 84
  entries by 9 starting states (the Hole, the Pattern, the Mirror each off; each not rolled
  back, rolled back before the Hole, rolled back before the Pattern), 756 cells, each
  asserting that the receipt names exactly the rows whose typed mark is shown after and was
  not before. No effect is to be asserted by a class given by hand.
- `00753e28` **C**: tests read a row's state from the typed mark, never from a caption's
  words (a seed renamed "waiting room").
- `147ebad7` **D**: the inventory of the panel's boxes reads Rust tokens, so
  `ids! (name)` with a space no longer escapes it.

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md: the rules, and what a reviewer does ("A
   reviewer replays the known faults, puts each back to see the tests fail, goes one step to
   the side, and lists every probe it did not run"; "A review is clean when it confirms no
   loss of work and no wrong part or number").
2. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md: N-242, N-253, N-255, N-258. **Each
   ruling is the architect's and may be wrong: where a ruling lets a false sentence, a late
   sentence or a silence through, say so as a finding against the ruling.**
3. In /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/ : `seed1-round4-brief.md` (what
   the engineer was asked), `seed1-handback-codex-5.md` (its word: every claim in it is to
   be checked, none believed), `review-ar-seed1-second-read.md` with
   `review-ar-2-evidence/` (the read it answers; `blind.rs.txt` holds two calls that failed
   before this round), `review-ar-seed1.md` (the first read: the class).
4. /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md: **the rules that are not
   negotiable. They bind you as written, with three changes for a reviewer:** you commit
   nothing; "your worktree" and "your report folder" are the two named below; where it says
   the whole runs are made once on the final head, yours are listed below.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , detached at
  `147ebad7`.** Its `target/` is warm: no `cargo clean`. You may add probe tests and take
  repairs out there, one at a time and never while a run of yours is building from it;
  **before you end it is as you found it (`git status --short` empty, HEAD `147ebad7`), and
  you commit nothing.**
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAT/**
  (probe sources, logs, the app's data and lock folders, parts, pictures).
- What the tag does: the frozen program of v0.34.3,
  /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid (and `solid-remote`
  beside it). The same rules for starting and stopping it.
- Parts to start from: `review-ar-2-evidence/auto-add.solid.unchecked` and
  `hole.solid.unchecked` (copy them into your folder under names ending `.solid`), and the
  three designer parts in
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-seed1/second/
  (`a-shaft.solid`, `b-flange.solid`, `c-link.solid`; copies only).
- The engineer's own logs and rule-out diffs are in
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/seed1b/ (read only). Make your
  rule-outs yourself; its diffs may tell you where to cut, not that the cut fails.
- **The app is started only hidden, with a file path and private folders, and stopped only
  with the remote client's `quit`** (the rules file gives the line). The binary has no
  `--help`: `solid --help`, a bare `solid` or an unknown flag opens a real window on the
  owner's screen. Never `kill` or `pkill`; never touch a `solid` process you did not start
  (the owner has one open, and other workers have theirs).
- Your share of the machine is four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
  before every cargo command. Four other workers are running; a long run is waited for in
  the foreground.

## What to do, in this order

1. **The known faults, replayed on the window** (hidden, release build of the head): the
   second read's finding 1 by its steps (seed off, Roll Back before it, then add a Sphere;
   then select another part; its heading; Select All) and finding 2 (the seed renamed
   "waiting room"). Give the bar's words at each step and the words of the next unrelated
   edit.
2. **Each repair put back out**, to see its cells fail on content: A (the set taken before
   the selection's upkeep again); the extra of `2eb8043e`; C (the caption's prefix); D (the
   text scan). For B: read `table.rs` and say whether any expectation still comes from a
   class or a list written by hand, count the cells from a run (756?), and judge each
   reason given for an entry that is not driven (the hand-back lists them): is one of them
   an act that can change which rows are idle and that no other test holds?
3. **The assertion at the hand-over.** Is `set_rows` reached from one place only, and is
   there any other way the tree's rows or a row's mark reach the window (a row redrawn by
   itself, the panel's sentence, the status bar's notices)? The typed mark "travels with
   the row in tests only": does the release program compute the marks and the receipt by
   the same code the tests run, or does a `cfg(test)` branch differ in anything but the
   check? Does `show_tree` now walk the document more often per take than it did (count,
   do not time)?
4. **One step to the side of the class** (each by a probe test on the real document types,
   or on the window):
   - the extra's own neighbours: a failure that does not go away; two edits one after the
     other, the second made before the first has settled (whose set is kept?); Undo while a
     build is running; a mark that comes and goes within one receipt (is the sentence taken
     back, and is what stays true?); a row that was idle, was masked by a failure for
     several edits and shows idle again (what is said, and is it true?);
   - changes of the idle set that no edit makes: a worker's failure or recovery reply
     arriving with no edit; a document replaced while a build runs (Open on a path given at
     start, Recent, recovery at start, Reload after the file changed on disk, by the test
     helpers that exist: never the system's file panel);
   - rollback's other ends: the anchor deleted; the anchor suppressed; Roll Back to before
     the Pattern and then an edit to the stock below; Roll Forward by the banner's button
     and by selecting a row after the anchor;
   - chains: a Pattern of a Mirror of a Hole with the Hole off, then the Mirror off too
     (which row is named, and when does the name change without a receipt?); two seeds off
     in two parts and one edit that touches both (one sentence each, none twice).
5. **What earlier rounds held stays held.** The first read's findings (a creation receipt
   never claims copies of a seed that is off; Duplicate; enabling; the mixed cell; the live
   caption) by their cells; and since `table.rs` was largely rewritten: list the test
   functions of the app's `refresh::tests` at `3dd33e4c` and at `147ebad7` and say which
   are gone or renamed and what now holds what each held.
6. **Truth of numbers and files.** The three designer parts and the two evidence parts:
   volumes on the head equal the tag's program's; a part opened and saved by the head is
   byte for byte what the tag's program saves; an off seed's file opened by the tag's
   program and by the head says the same of everything but the idle mark and sentence.
7. **The oracle the status tables share.** The round changed `health_table.rs` and
   `health_table/notices.rs`, and `refresh/tests/orders.rs` calls
   `health_table::notices::take`. The engineer ran the notices table alone (7 tests). Say
   which tests of the three status modules reach the changed code, and run
   `refresh::tests::health_table` whole on the head, once (it is long: wait for it); of
   `orders` and `meanings`, run what reaches the changed code if that is a part of them,
   and otherwise say what you did not run.

## Runs

`refresh::tests::seed_off`, the notices table, `patterns::`, `combine::`, `recent`,
`tests::sources`, the tests of `selection` and `history`, the model's tests of
`repeats_nothing_for`; item 7's. Not the app's whole crate (the engineer's run of it without
the three status modules: 1,134 passed, 4 ignored; say only whether its log supports that),
not the demos, not the volumes script: those are run once on the tree that holds this
version's branches.

## Hand back

Your final message is your report (you cannot write it as a file with the Write tool; keep
logs and probes in your folder through the shell). First line: **Clean** or **Not clean**
(clean: no loss of work, no wrong part or number, no false sentence, no sentence said late,
twice or not at all, each repair held by a cell that fails with it out, nothing earlier
dropped). Then: the findings, worst first, each with steps, the words seen and the words
expected, and marked against the code or against a ruling; the replays' words; each
rule-out with what failed; the side steps, a line each with the verdict; the runs with
counts and real/user/sys seconds; **every probe you did not run**; the state you left the
worktree in. If a finding is of the receipt's class again, say whether the rule (the
sentence follows the marks shown) is wrong or its implementation is.
