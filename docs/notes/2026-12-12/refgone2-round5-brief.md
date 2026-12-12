# `refgone2`, round 5: brief for a fresh engineer (2026-12-12, decision N-238)

You take over the branch `refgone2` of Solid, a 3D CAD application in Rust
(/Users/edwardtan/git/solid-new). Four rounds were written by another engineer, who is not
resumed: the project's rule is that after a third round on one class of fault the work goes
to a fresh engineer, briefed from the reviewer's report. You start from that report and
from the code, not from the earlier engineer's reasoning. The reviewer (of the other kind
than you) reads your round before anything merges, and will put each of your repairs back
out to see its test fail.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/refgone2 , branch `refgone2`**,
  head `b5dba7fc`, clean. Its `target/` is warm and built against the right copy of the
  platform (reached through `../mp`, read-only): do **not** run `cargo clean`.
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/refgone3/**
  (create it; probes, private copies for rule-outs, logs, the hidden app's data and lock
  folders, parts, your notes).
- **The rules: /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md . Read it
  first; every line binds you.** In short: edit only in your worktree and your report
  folder; commit only on `refgone2`; four threads on every cargo command
  (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`); the app only hidden, with private
  folders and a file path, ended with the remote's `quit` (the binary has no `--help`: an
  unknown flag opens a real window on the owner's screen); never `patch`, `log`, `ni`, `ns`,
  `nrb`, `nrd`; never `kill`; no network; nothing detached; a rule-out only in a private copy
  with a target folder of its own; times from `date`, figures from a command's output.

## Read, in this order

1. /Users/edwardtan/git/solid-new/AGENTS.md ("Done means", "Checking the running app").
2. The reviewer's fourth report, which is your brief's source:
   /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-al-refgone2-fourth-read.md .
   Its probes and parts: `docs/notes/2026-12-12/review-al-4-evidence/` (sources kept as
   `.txt`, parts as `.solid.unchecked`: copy a part into your folder under the name
   `.solid`), and, while the session folder lasts, everything it made:
   /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read4/ (read
   only).
3. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md : N-223 (the three designs this
   branch builds: Delete's question, one record for each edge, stored text of unknown
   form), N-229, N-238 (this round's rulings), and for Part B N-135 (point 5) and N-151.
4. The earlier engineer's last hand-back, for what exists and where:
   `docs/notes/2026-12-12/refgone2-handback-opus-4.md`.

## First

`git merge main`. `main` has gained two test files (`points1b`), documents, and changes to
the changelog's v0.34.3 entry. Keep `main`'s v0.34.3 entry word for word; this branch's
piece stays under its own `## v0.34.4` heading above it.

## Part A: what the fourth read found in the three designs (today)

In this order. Each repair has a cell that fails on content with the repair taken out, and
you show that by a run.

**A1. A sketch's references: one record for each edge.** Two or three lines of one sketch
that are found as the same projected edge give two or three records, and the notice, the
selection's status and the panel each say the same sentence two or three times; `main`
says it once (it dropped repeated strings, which this branch rightly took out). Cause, by
the reviewer's reading: `crates/engine/src/part_reference/solve.rs` (about line 376) gives
every record `edge: None` although the resolution (about line 400) knows which projected
edge was found, so `UnheldEnd::merged` (`crates/engine/src/edge_set.rs`, keyed by owner
and edge) cannot merge them. Give a sketch's record the identity of the edge it was found
as. The index is into one projection's list: say how two different edges can never share
a key (two sources, two bodies), and hold it with a cell. Cells: the reviewer's
`sk-same` (twice), `sk-gone` (three times), and `sk-three` (two sentences, each twice, on
`main` too: an older partial overlap that the merge must also close), in each of the
three places; its `guardproj.rs` has three tests that fail today at
`app/src/tests/status.rs:51`. Make them a table from lists (lines on one edge: 1, 2, 3;
what happened to the end: ends elsewhere, its face gone, both; the three places), not
three cases.

**A2. Two different edges that read alike.** `outer.solid` and `outer-c.solid`: two
distinct 45 mm edges whose records are rightly separate, with word-for-word identical
sentences, said twice in the status and the panel; the application's own guard against a
repeated sentence (`status.rs:51`, in tests) fires. *Ruled (N-238):* the records stay one
for each edge and the counts stay counts of edges (Edges still says "2 edges, 2 whose
end face is gone"). **Sentences that are identical word for word are said once, followed
by how many more edges they are true of**: `<the sentence>. The same is true of 1 more
edge that reads the same` (`of 2 more edges that read the same`). It is done in the
model's one function (`Document::unheld_words`), so the notice, the panel and Edges agree.
It is not the old dropping of repeated strings: the number is said. If the words are
clumsy where they land, improve them and report the exact words. Cells: the two parts
(hand volumes 79195.284 and 79169.585, derived in the report), three edges alike, two
edges of different lengths (two sentences, each once, no fold). Rule-outs: with the fold
out the guard fires; with the number left off, a cell fails on the words.

**A3. A saved pick with no description, through the real caller.**
`Document::finish_edges` (`crates/model/src/document/finish_edges.rs`, about line 191)
calls `describe_pick` before `edge_subject` tests the description for emptiness, so the
mark is already appended: Edges quotes `The edge saved as " (owner removed)" is gone`, and
on open the failure reads `Chamfer 1:  (owner removed) is gone.` Both lose their subject.
N-223's ruling stands: `The edge saved with no description (owner removed) …`. The
emptiness is of what was saved, tested before anything is added to it; and the failure's
sentence on open takes the same subject (that blank is older than this branch and is on
`main`: repair it here). The cell goes through the real caller: a document whose saved
description is empty (made through the model, as the reviewer's `names.rs` `read_empties`
does), saved, opened again; the failure's sentence, Edges' status and the notice are
asserted whole.

**A4. Two repairs that no cell holds.**
(i) *Clause (c) of `Document::makes_faces`* (a row that is itself switched off makes no
face): with it out, all three rim tests and the 90 cells pass. The reviewer's case holds
it: `self-off.solid` and `self.rs` (`read_self`): a 6 mm blind Hole 19 mm from the axis
that cuts through the outside rim, switched off, then Cut 1 deleted: the question is
"Delete Cut 1 together with Box 1?" and the part is 25070.957 mm³. Put the case's shape
into the table's lists if a list can carry it (the row that makes the end face is itself
the row switched off), and otherwise as named cells; (c) out must fail.
(ii) *Stored text.* With the old test of the description's suffix put back in place of
the test on the face's curve, all 30 `refgone` tests pass (`curve-all.diff`). Either find
the saved input on which the two differ and make it a cell (a description that ends as the
old suffix did while its curve is still in the sketch; a curve that is gone whose
description lacks it), or show from the code that no file can tell them apart and say so
in one line. Do not add a test that cannot fail.

**A5. The record.** In this branch's changelog piece: the opening rule for Delete says
"only where", which is too strong as a statement about the part (the twelve overcalls
become whole without the condition; both ends gone with another notch left does not make
the rim whole): say it as the test the plan applies. The sentence on one record for each
edge is true of sketches only after A1, and names A2's fold. And a warning of the build:
`State::row_notes` (`app/src/patterns.rs`, about line 704) is used only by tests.

## Part B: the split edge (after Part A is committed; diagnosis before code)

*Found by hand on `main`, and here.* A Fillet's edge is split by a Cut put in before it;
the Fillet fails with "has split"; in Edges the designer clicks one of the two pieces, and
the saved pick is at once taken as the **other** piece: "Picked: 2 edges, 29 mm in all",
Take Away Lost is no longer offered, Return rounds both. The reviewer's reproduction:
`dall.py` and `d-edit.solid` (Roll Back before Hole 1, Front, Sketch on Face, rectangle
(50,15) to (70,20), Extrude Cut, Through All, Roll Forward; Edges; click the lower piece).
Its hand figures (`dresults.py`): the lower piece alone 36132.843 mm³, both 36105.889,
the row failed 36161.814. It traced the cause to `crates/engine/src/edge_match.rs`, about
lines 226 to 236: an edge that another pick of the row is found as by its own ends is not
a candidate, and when one candidate is left it is taken. That is decision N-135, point 5,
the architect's rule. It is sound for two picks that a row saved side by side on two
pieces; it is wrong for a click made **after** the split, which may be a piece of the
saved pick's own edge.

*Ruled (N-238):*
1. **A click in Edges selects the edge clicked and no other.** A pick that is lost when
   Edges opens is not found again because of anything picked while Edges is open.
2. **A click on a piece of a lost, split edge answers that pick: the piece takes its
   place.** The lost pick leaves the row with that click, as Take Away Lost would have
   taken it; the status says so in its own words (for example "Picked: 1 edge, 15 mm in
   all. It takes the place of the edge that had split"); the other piece stays unlit and
   is one more click for a designer who wants both. Escape leaves the row as saved; Undo
   after Return brings the saved pick back.
3. A click on an edge that is **not** a piece of the lost pick changes nothing about it:
   it stays lost "until Take Away Lost takes it out", which is then true.
4. **The build's rule is not changed** for picks a row holds side by side: no stored part
   that builds today builds differently. Show it: the 104 lines of the `refgone` table,
   the tracked parts' round trip, and the volumes script unchanged.
5. Through the seam: the app learns which edges are a lost pick's pieces from `engine`,
   not from a kernel type.

*Diagnosis first, written down before you build:* on `d-edit`, why are both pieces
candidates of the saved pick (which condition of `kept` does each pass), and does `engine`
already tell the app a lost pick's candidates? If the premise of ruling 2 does not hold on
the part (the clicked piece is not among the lost pick's candidates, or the row is saved
in a way the build then resolves by point 5 anyway), **stop Part B and report what you
found**: do not make another rule.

*One step to the side, each a cell or a line saying why not:* two lost picks whose pieces
overlap, one click; a found pick and a lost one, a click on an edge that is no piece of
it; the piece clicked and then clicked away again (what is the row then, and does the
guard on the last edge hold); Chamfer as well as Fillet; the same after save and reopen
(the bytes after Undo equal the bytes before). Held by a table from lists (tools: Fillet,
Chamfer; pieces: 2, 3; which is clicked; exits: Return, Escape, Undo, Redo, reopen), each
cell asserting the saved picks, the status's words and the volume against a hand figure.

## Runs

While you work, narrow: the model's `--test refgone --test delete_table` (about nine
minutes each at four threads) and its file tests; the app's `edge_edit::`, `patterns::`,
`tests::seam`, `delete_question`, `refresh::tests::health_table::notices`; and **the
engine's whole crate**, since you change the engine (459 tests, about six minutes). Not
the app's or the model's whole crate, not the demos, not the volumes: those run once,
after today's release check.

## The hour

A release check runs alone on this machine this afternoon and waits for every worker.
**At 15:30 by `date` you stop**: everything committed on `refgone2`, the tree clean,
nothing of yours running. You are resumed after the check for what is left and for the
whole runs. So: Part A today, in its order; Part B's diagnosis if time is left; Part B's
code after the check.

## Hand back

Your final message is the report (you cannot write report files with the Write tool; keep
working notes in your folder by shell). At most 400 words: for each of A1 to A5 what
changed and where, the cells' names, and the rule-out's result (what failed, how many);
A2's exact words; A4 (ii)'s answer; Part B's diagnosis and how far it is built; every run
with counts and real/user/sys seconds; what you did not run; the head.
