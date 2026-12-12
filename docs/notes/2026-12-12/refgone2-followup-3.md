# `refgone2`, round 4: the third read's three steps back, by design and not by spot repair

From the architect, 2026-12-12 (decision N-223). To the engineer of `refgone2`, on the same
branch and worktree (`.worktrees/refgone2`, head `983ba2d7`).

Review AL's third read of your round 3 is **not clean: three steps back from `main`, no
loss of work, no wrong part or number**. What it confirmed: your four cells fail with
their repairs out (6, 8, 6 and 2 faults); the second read's four findings are repaired on
the parts they were found on (pair, pair-suppress, the four two-pick parts, the four row
names, the sixth cell at 25015.016); the changelog's figures; 184 model tests, 115 app
tests, 39 volumes, 1,266 tracked parts with no new notice; 36 save sequences byte for
byte. Nothing of round 3 is merged: `main` keeps the second read's state.

Read first, both read-only for you:
- the report: `/Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-al-refgone2-third-read-report.md`
  (its message is `review-al-refgone2-third-read.md` beside it);
- its parts and probes: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read3/`
  (`parts/stock.solid`, `stock2`, `nested`, `nested-off`, `deep-skip`, `array-skip`,
  `mirror-skip`, `clear-miss`; `trikind-start`, `trikind`, `trireverse`, `held`,
  `opposite`, `tricap`; `old-before`, `old-after`; the probes `plan.rs` (`read_stock`),
  `stockui.py`, `kinds.rs`, `triedges.rs` (`read_triples`), `oldwrite.rs`, `legacy-ui.py`,
  `raw-probe.sh`, `names.rs`, `wide.rs`). Copy what you need; change nothing there.

Each of the three repairs of round 3 answered the case the reviewer had found and was
wrong one step to the side of it. So this round is ruled as three designs, each held by a
table generated from the lists that define its class, and not as three more cases.

## 0. First

`git merge main` (it has gained `close2`, in the sketch tools, and documents; no conflict
in code is expected). **The changelog:** v0.34.3 will be tagged without this round, so
its entry must say what `main`'s says: put back, exactly as on `main`, the passage "Left
by review AL's second read ..." and the "five of them ... (the sixth ...)" sentence that
`983ba2d7` took out. After your last commit `git diff main -- CHANGELOG.md` shows only
lines added under the v0.34.4 heading.

## 1. Delete's question never leaves out a dependent it cannot be sure survives

**The fault:** `stock.solid` (the rim of three notches with Cut 3 switched off): Delete on
Cut 1 asks "Delete Cut 1 together with Box 1?", and Chamfer 1 then fails at 25080.096;
`main` names the Chamfer. `Document::makes_faces` walks up from the divider and returns
false at any switched-off ancestor, though a switched-off row passes its stock through:
only its tools are dropped. The same from Cut 2 (`stock2`), two levels deep, from a
switched-off Hole in the first tool (`nested`), and for a pattern's and a mirror's copy
(`deep-skip`, `array-skip`, `mirror-skip`).

**Ruling.**
- **Where the plan is not sure, it names the dependent.** An overcall costs the designer a
  second look; a miss costs a failed row they were not told of. The rim's exception is the
  only place the plan may leave a dependent out, and it may do so only where every row at
  the rim's stored ends **certainly** makes no face after the answer:
  (a) it goes with this answer; (b) it is no longer in the document; (c) it is itself
  switched off; (d) it is a tool, not the stock, of a row that is switched off, at any
  depth. The stock of a switched-off row is live.
- **A row rolled back is live.** N-214's first ruling named it with the deleted and the
  switched-off, and that was wrong: the reviewer showed that with the bar rolled back the
  plan's present question is the right one for the whole part (both answers build
  25080.096 once rolled forward, and only the one keeping Chamfer 1 reports its failure).
  Nothing to change there; one cell holds it.
- An enabled row that makes no face (a cut that misses the part: `clear-miss.solid`)
  stays an overcall. List it in the changelog as a limit; do not try to predict it.

**The table** (in `crates/model/tests/delete_table.rs`, generated, built of real
documents): the divider's place under its parent (stock, tool) x depth (1, 2) x which row
on the path is switched off (none, the divider, its parent, its grandparent) x what the
divider is (a Cut, a Hole in the first tool, a pattern's copy, a mirror's copy) x which
notch is deleted. Each cell asserts the question's words and what **each** answer builds
against a hand figure, and one check runs over all of them: **no answer leaves a row
failed that the question did not name.** Rule-out: with the walk as it is in `983ba2d7`,
the stock cells fail on that check.

## 2. An edge has one record of the ends it no longer has, however many picks found it

**The fault:** `trikind.solid` (three stored picks, the left, middle and right pieces,
found as one edge; the outer two have one kind of end each, the middle one both): Edges
says each of the two sentences twice. Round 3 keeps every pick's end and removes repeats
by comparing whole messages, which does not see two picks that overlap in part. The row's
own notice repeats in this case on `main` too (older).

**Ruling.** For one edge of the body, the ends its stored picks no longer have are merged
into **one record**: the faces it no longer ends at, and the faces that are gone, each
once. **One function of the model makes the sentences from that record, and the row's
notice, the properties panel and Edges' status all call it.** No caller removes repeats by
comparing strings (`edge_edit.rs` and `patterns.rs` both do today). The count stays by
edge, by the precedence above `edges_count_words`. This repairs the row's notice in the
three-pick case as well; say so in the changelog as an older fault repaired.

**The table** (`app/src/edge_edit/tests.rs`, and the model's test of the function): picks
found as one edge (1, 2, 3) x kinds over them (elsewhere, gone, both; for 3, the
reviewer's overlap) x order of the picks x Fillet, Chamfer: each sentence exactly once in
the row's notice, in the panel and in Edges' status; the counts; the volume by hand; then
Return, the saved file, reopen. Beside it the reviewer's `held` (one such edge beside an
edge that holds: 78329.204), `opposite` (two edges of opposite kinds: 78386.283) and
`tricap` (the cap of three notices). The cells go through Return: the app's own guard
against a repeated sentence (`app/src/tests/status.rs:51`) fired there in the reviewer's
harness. Rule-out: with the repeats removed by whole messages again, the three-pick cells
fail.

## 3. Whoever makes an edge's words knows their form; stored text of unknown form is quoted, never dressed

**The fault:** `old-after.solid` (written by the model as it was at `0a38d5c1`, format
13, a Chamfer on the rim of a through Hole, the Hole then removed): Edges says "The the
edge between the top of Box 1 and the wall of Hole 1 (owner removed) is gone". Round 3's
`edge_subject` writes `"The {description}"` for a name of two rows' faces, which is right
only for words that begin "edge at". Where an owner is gone and the file kept no record
of it, `PickName::saved_words` falls back to the description the file holds
(`crates/engine/src/pick_words.rs`), and that text begins however the build that wrote it
began it. `main` says "The edge between ...".

**Ruling.** `PickName::words` already knows the difference: it answers with words made
now from the name's faces, or with nothing, and only then is the stored text used.
- **Words made now**: the sentence's start is chosen by what the edge is, as round 3 does.
- **Stored text**: it is never given an article, a capital, a prefix or a cut. It is said
  whole inside a frame that is true of any text:
  `The edge saved as "the edge between the top of Box 1 and the wall of Hole 1" is gone`
  (where "(owner removed)" goes, inside or after the quotation, is yours to choose; say
  which and keep it one way).
- The same for the one test of a description's ending that is left, in
  `finish_edges.rs` at about line 240 (the words of an end's face are searched for
  " along Curve N" to say "along a curve no longer in its sketch"): decide from the face's
  curve and whether its sketch still has it, not from how the words end.
- This is N-214's third ruling ("no form of a sentence is decided by reading the text of
  a description") with its reason made plain: text the build did not just make has no
  known form.

**The cells** (`crates/model/tests/refgone.rs`): the real old file as a fixture (copy
`old-after.solid` and `old-before.solid` into the test's fixtures; a file added under a
folder a recorded corpus covers is checked against that record, N-130), each whole
sentence in the notice and in Edges' status; hand-made names with stored text beginning
"the edge between", "edge at", "The edge", a row's name, and nothing; your four row names
of round 3 unchanged. Rule-out: with `"The {description}"` back, the old file's cell
fails on its words.

## 4. The app's caller

With only the lost-edge caller in `app/src/edge_edit.rs` (about line 116) put back to the
raw words, all 100 selected app tests pass. One app cell reads Edges' status for a lost
edge on a row named "the edge" (the reviewer's `raw-probe.sh` on `prefix-lost.solid`),
and fails with the old caller.

## Runs

Narrow, under four threads (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`): the model's
`refgone`, `delete_table`, `silent_ends`, `delete_designer_parts`, `delete_only_states`,
`delete_references`, `delete_with_dependents`, `opens_as_main`, the file round trips
(`every_tracked_part_round_trips`); the app's `edge_edit::`, `patterns::`, `tests::seam`,
`refresh::tests::health_table::notices`, `delete_question`. **Stop before the whole
crates, the demos and the volumes**, as last round: they are run once, on the head the
fourth read leaves standing.

**Hand back by 15:30 by `date`** with what is done by then (a release check runs alone
later today and waits for every worker): at most 300 words: for each of 1 to 4, the cause
as a run showed it, what was built, the table's size and what fails with the repair out;
what is not done; what you did not run; the head. This is the third repair round on each
of these three kinds of fault; a fault of one of them found after it sends that part to
an engineer who starts fresh (AGENTS.md).

## Rules

As in your brief and in every round: your worktree and branch only, never `main`; nothing
under `docs/notes/` or in another worktree; no change under `vendor/`; the app only
hidden, with private folders and a file path, stopped with the remote's `quit`; the
binary has no `--help`; never `patch` (use `git apply`); nothing detached; a rule-out
never in the tree a run builds from; four threads; times from `date`; a failure reported
as a failure and a check not run as not run.
