# loftmatch1, round 5: the wedge is priced where it is left; the cutter's repair waits for the chain's end (message to the Opus engineer), 2026-12-19 (decision N-549)

Your table is accepted. Items 2, 3 and 4 are closed as you left them,
and item 1 stopped where the rule said it should.

## Ruled (N-549)

**Law J (e) stays the law and is not built on this branch.** The
repair is right on 94 of 94, and it exposes a fault that is `main`'s
and not the cutter's: the second pick at the corner cuts a 20 mm edge
nobody picked, because the chain runs on through a vertex where two
sharp edges meet at under 35°, and the first finish's rails (27°) do
not count as edges. A row that holds would fail, on a part that is not
what was picked. Your option (ii) would put a second rule, on how a
pick chains, into a branch that has been read twice for something
else. What tells the triangle route where a picked edge ends is a
question of its own and gets a measurement of its own before any rule:
`chainend1`. Your `item1_repair.diff`, the corner row, the boss's
notch at a leaning foot and the notes part whose last row goes from
refused to a wide wrong interval are kept in the notes for it
(`docs/notes/2026-12-19/loftmatch1-round4-evidence/`).

**For this branch the figure is made true. Law J (f):** where a
finish's cutter stops square at an end and the stock lies beyond that
plane, the wedge it leaves is in the figure's doubt. The bound is what
your `end_overrun` already computes: the section's area times the
overrun that was not taken (`clear`, without the 0.02); the wedge lies
inside that prism. No new number. In N-499 I did not choose "widening
the doubt of every finish by the wedge", which coarsens right figures.
This term is not zero only at an end that leaves a wedge, so the only
figures that lose digits are the ones that are out of their step
today. The solid keeps the wedge, as on `main`, and the changelog's
still-open sentence goes on saying so.

## Round 5

**First, one thing I have not measured:** where a finish's doubt is
made on the head (file and lines), and how a term added there reaches
the written figure on each route (the preview from triangles; a final
answer from triangles; an exact final answer, which must not carry
it). If it cannot be done inside `crates/engine/src/finish.rs`,
`digits.rs` and `display.rs`, stop there with what you found.

**Then the table, `round5_doubt.tsv`, with the change private.**
Before is `279cee0a`; after is `279cee0a` with the term.

- (a) The nine saved Chamfers, the control and your 84: the triangle
  figure (it does not change: show it by equality), the doubt, the
  written figure and its step, holds or not. A written figure holds
  when it is within one step of the hand figure (N-538).
- (b) The Fillets on the same edges, the 10 and the 348: the wedge is
  there too. Written figure and step, before and after.
- (c) Every side step of round 4's (c), the two-feature corner among
  them: written figure, step, holds, before and after.
- (d) What is on record: the last rows of the 1,345 tracked parts on
  the triangle route, and their final answers: every row whose written
  figure or step changes, listed, with the term and, where you can
  give it by hand, the true wedge. `tools/gate/volumes.txt` (no solid
  changes, so no line can: confirm it by its test). Every test on
  `main` and on the branch whose expected written figure changes. The
  demo scripts that finish a leaning edge (none expected: say how you
  looked).
- (e) The bound against the truth: for the cells with a hand figure,
  the term over the true wedge (0.025 over 1/120 for the first), the
  smallest and the largest. **A true wedge larger than its term is a
  stop.**
- (f) Where the term is not zero: the count over (d). Each such end
  must leave a wedge; a term on an end that leaves none (a right
  figure coarsened) is listed.

**Go on only if** every row of (a) holds after; nothing in (b), (c) or
(d) that holds before fails after; no true wedge exceeds its term;
`volumes.txt` and every demo figure are unchanged. An expected written
figure of a test that becomes coarser and stays true is allowed, and
listed. Otherwise stop with the table.

**Then commit:**

- the term;
- a class test generated from the saved finishes and your generated
  set, asserting that each written figure holds, **which fails with
  the term taken out** (show the take-out and its panic line);
- `crates/engine/tests/loft_saved_finishes.rs`: its `CHAMFER_END`
  allowance kept or tightened; say which and why;
- the changelog, true to the build: the wedge stays; what the figure
  now says and to which digit; the cutter's repair named as waiting
  for `chainend1`.

**Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release,
offline, one at a time): the engine's whole crate; the model's whole
crate (N-522); `tools/gate/volumes.sh`; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
Not yours: the app's whole crate and the demos; they run on another
machine on the trial.

## Rules

As in your brief: your worktree is `.worktrees/new/agyB`, branch
`loftmatch1`; you commit there and nowhere else; nothing under
`/Users/edwardtan/git/mp` or `vendor/` is touched; no app window is
needed; never `kill` or `pkill` in any form; temporary instrumentation
is out before a commit; a wait has a bound and an end you can reach,
and does not spin; `git apply` or `/usr/bin/patch`, never the bare
`patch`; temporary files under your folder.

## Hand back

Your last message is the report and its only copy: where the doubt is
made; the table's counts for (a) to (f); the go-on rule and its
answer; the commits; the take-out; the runs with exit, passed, failed,
ignored and seconds; times from `date`; what was not run;
`git log --oneline 279cee0a..HEAD`; `git status --short`.

**The timebox.** This is the second round on the wedge. If the term
cannot make (a) hold without failing something that holds, the table
comes back and I cut.
