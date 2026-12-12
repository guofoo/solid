# Brief: `seed1`, a repeat whose seed is switched off says why it makes nothing

From the architect, 2026-12-12. Decisions N-188 (2) and N-203 (in `docs/DECISIONS.md` on
`main`). A repair for v0.34.4. Read `AGENTS.md` first.

## What the designer met (the thirteenth by-hand session, on v0.34.2 as tagged)

Report: `docs/notes/2026-12-11/by-hand-13-report.md`, finding 3, and its lines 32 to 38.
On each of the session's three parts (copies are in `docs/notes/2026-12-11/by-hand-13-parts/`,
kept as `.solid.unchecked`):

- `c-link`: select Cut 1, tick Suppressed. The bar says "Cut 1 suppressed"; the tree says
  "Cut 1 (suppressed)"; **Mirror 1 is an unmarked row, its panel says nothing, and nothing
  is said anywhere**; the volume is 21323.893 (both holes gone, which is right).
- `a-shaft`: Hole 1 suppressed: Linear Pattern 1 is unmarked and its caption loses its
  count.
- `b-flange`: the same with Circular Pattern 1.

The designer's words: "Silently does nothing." Its wish: "Children suppressed with their
seed (or a warning on the pattern)."

## What the build does, and why

It is the rule `seedoff` made (decisions N-127, N-129; `crates/model/tests/seed_off.rs`,
`app/src/refresh/tests/seed_off.rs`): a feature repeat repeats what the row below it made;
a row that is switched off made nothing; a repeat that stands on a row that made nothing
makes nothing, at any depth, and hands its stock on unchanged.
`Document::repeats_nothing(id)` (`crates/model/src/document/patterns.rs`) answers it, and
the app uses it to give such a row "no count and no notice of its own" (`patterns.rs` lines
713 and 809 on `main`). **The geometry is right and stays as it is. What is wrong is that
the row does not say it.**

## What it must do (the rulings)

1. **The row says why.** A feature repeat that repeats nothing because a row of its chain is
   switched off carries a mark that names that row, in the form the tree already uses for a
   row that waits: `Mirror 1 (Cut 1 is suppressed)`. The row named is the nearest row down
   the chain that is itself switched off (in a Mirror of a Pattern of a Hole with the Hole
   off, both repeats name the Hole; with the Pattern off, the Pattern says "(suppressed)"
   and the Mirror names the Pattern). The mark is there at every take while it is true and
   gone in the take the seed is enabled. A row that is itself suppressed, rolled back,
   failed, waiting or checking keeps the mark it has today: this mark is for a row that is
   otherwise whole.
2. **Its panel says it.** With such a row selected its panel carries one sentence: what it
   repeats, that this is switched off, and that the row makes nothing until it is enabled.
   Use the words the panels already use for these things; do not introduce "seed" if no
   panel says it.
3. **The receipt of the edit says what else went.** The receipt of a suppression that
   leaves repeats with nothing to repeat names them: "Cut 1 suppressed. Mirror 1 repeats
   nothing while it is." Two are both named; more than three are counted. Enabling says
   what it says today. Undo and Redo of either say what a suppression or an enabling says
   through them today, with the same addition.
4. **It is not health** (decision N-203, which corrects N-188 (2) on this point). The
   designer switched the seed off; a row idle for that reason is a state they chose, as
   "(suppressed)" is, and the bar does not repeat it at every take or count it toward its
   three notices. So: no sentence on the bar from this state except in the receipt of the
   edit that made it. The oracle of the status table
   (`app/src/refresh/tests/health_table/notices.rs`) treats this mark as it treats
   "(suppressed)".
5. **Nothing else changes.** No volume, no saved file, no count of any row that still
   repeats something. A whole-body repeat (a Mirror or Pattern of a body) is not this case:
   it repeats the body as it stands.

## The cells (a repair is done when its test fails with the repair taken out)

- `app/src/refresh/tests/seed_off.rs` is the app's table over this class (it holds ruling 2
  of `seedoff`: no count, no notice). It gains, in every cell it has, from the lists that
  define the class (the routes, the kinds of seed, the depth of the chain, which row is
  off): the row's caption exact, naming the right row; the panel's sentence; the bar with
  no sentence about it at a take after an unrelated edit; and, enabled again, the caption
  back to what it was. Where the model's `seed_off.rs` asserts `repeats_nothing`, a query
  beside it that names the row is asserted in the same cells.
- The three by-hand parts as three tests through the window's own path (select, tick
  Suppressed, read bar, row, panel and volume; untick): 21323.893 and 20318.584 on the link
  (the session's figures; its hand figures for the other two are in the report).
- The receipt: one repeat, two, four (counted), a chain (both named), and a suppression
  that leaves no repeat idle (nothing added).
- Rule-outs by a run, each: the mark taken out; the panel's sentence taken out; the
  receipt's addition taken out; the oracle's line taken out (a cell then reports an
  unexpected notice or a missing one: say which).

## Where, and the rules

Your worktree and branch are given in your prompt, with the rules that are not negotiable.
The mark is made in `app/src/combine/tree.rs` (`Mark`, `marked_rows`, `tree_rows`); the
panel's and the notice's words in `app/src/patterns.rs`; the receipt where the Suppressed
box is handled (`app/src/actions.rs`). The model gains at most one query. UI code reaches
geometry only through `engine`; nothing under `vendor/`. Another branch that merged before
you (`refgone2`) changed `app/src/health.rs` and the notices oracle: read its cells before
you add to them.

## Hand back

At most 250 words, **Can this be merged** first; the commits; each ruling with its cells
and what they fail without; the runs with counts, wall time and the head each ran on (the
app's whole crate, the model's whole crate since you touch its tests, the 34 demos, the
volumes: all 39 as recorded); the changelog piece under v0.34.4, which also corrects the
sentence the session found too wide ("a repeat that adds or removes nothing is a notice
said at every take": not when its seed is switched off, and why); what you did not run;
what is open.
