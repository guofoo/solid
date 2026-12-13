# Review AT, second read of `seed1` at `cc3b7aab` (Opus): clean, 2026-12-13

The reviewer's report, word for word, as it reached the architect at 03:13. The message it
answers: `review-at-seed1-second-read-message.md`. Its first read:
`../2026-12-12/review-at-seed1.md`. What followed: decision N-275. Its probe file and its
rule-out are copied in `review-at-2-evidence/`.

---

Clean. Review AT, second read of seed1 at cc3b7aab (round 5). It answers my first read's findings 1 and 3, and finding 2 stands as N-264 ruled. I found no loss of work and no wrong part or number. Started 02:43:30 PST, ended 03:12:48 PST, Sun Dec 13 2026.

FINDINGS (worst first; none blocks)
1. Low, a weakness in the test, not a product fault. Detecting the marks-based regression in the Pattern(Circular) in-flight cell depends on timing. I put the set back to the marks shown and ran commands_while_checking. The Circular cell passed, so it missed the regression. In the engineer's identical rule-out (round5/marksall.txt:218-219) the same cell failed with "Circular Pattern 1: 6 of Box 2 ... Mirror 1 repeats nothing while Linear Pattern 1 is suppressed ...". The product code takes no part in this, since the set comes from the model. Many other cells and the five checking.rs tests fail every time, so the regression is still held.
2. Not a finding, noted for the record. The hand-over check accepts Failed, Checking or Waiting on an idle row for as long as it lasts. A stuck stale failure on an idle repeat would therefore not trip it. N-264's rule is "idle or a mark that outranks it", and the code matches that rule.

ITEMS
1. Second acts during "(checking)". My probe file is back (adapted: idle() now takes doc and rollback). Results with Linear Pattern 1 off and Mirror 1 showing Checking at the act:
   - Fit, Select (Hole 1), Rename (Bore), Undo, Open, one edit, the control: all silent and passing.
   - Two acts in one check (Fit, then Rename): silent.
   - Hole 1 off, with a Fillet under it made to fail: Mirror 1 read "(checking) Checking" at the act. Control, Fit, Select Box 1, Rename to Plate and Undo were all silent. The final bars were "Fit to view. Fillet 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built", and Mirror 1 went back to "(Hole 1 is suppressed) Idle".
   - Mirror 1 off: nothing is idle, and Linear Pattern 1 was still Built when the act came, so this variant never reached "during a check". All three acts (Fit, Rename, Undo) were silent, which follows trivially.
   The engineer's own five checking.rs tests pass.
2. idle_repeats(&Document, Option<ItemId>) (refresh.rs:32) is handed only the document and self.s.rollback. It calls doc.rolled_back_rows, doc.tree_order, doc.item(..).suppressed and doc.repeats_nothing_for, all of them Document methods. None touches failures, bodies, the worker or build state. Grep finds two callers, both in refresh.rs: say_newly_idle (201) and the cfg(test) check in show_tree (438). No other production code computes the set. The other repeats_nothing_for callers are State::mark (tree.rs:87, which draws the mark) and idle_words (patterns.rs:880, the panel's sentence). The rows in play match the tree's: it uses the same rolled_back_rows(anchor) as State::rolled_rows (history.rs:160), and the same walk order as marked_rows. marked_rows' one skip (Imported at depth 1) is never a repeat.
3. The hand-over check. A row in the set cannot show RolledBack or Suppressed, because the set excludes both. It cannot show Building or Built either, because State::mark puts Idle ahead of both. So for a row in the set, only Idle(cause) or a failure mark can appear, and the check is exact there. A row outside the set that shows Idle fails the check. Rule-out: the set made from the marks shown, with the cfg(test) block disabled:
   - These fail: the 5 checking.rs tests, the round-4 regression test a_check_during_an_edit_does_not_make_an_old_idle_mark_new, controls_while_checking, fields_while_checking, and my at_fit and at_hole_off probes.
   - In commands_while_checking, 54 of 60 cells fail. Each says, for example, "Top view. Mirror 1 repeats nothing while Linear Pattern 1 is suppressed ..." where nothing should be said.
   - Six cells pass: Discard(New), Suppress(false), RemoveFeature, RollBack, Delete and Pattern(Circular), which is finding 1.
   - Why the five survive: New resets idle_seen. Suppress(false) enables Linear Pattern 1. RemoveFeature and Delete remove Mirror 1. RollBack (anchored at Hole 1) rolls Mirror 1 back. In each case Mirror 1 is no longer idle in the model after the act, so both rules rightly say nothing and no cell could tell them apart. None of the five is a hole.
4. What round 4 held stays held:
   - Both window replays on the hidden window: all 66 lines of words are identical to my first read (diff empty). Examples: "Added Sphere 1. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed"; the same after "Selected Box 2", "Selected Part 2" and "Selected 2 objects: Mirror 1, Box 2"; and the "waiting room" renames.
   - Cell count from my run: 60+180+180+180 commands, 6+54 controls, 162+18 fields = 840. The tenth state accounts for 60+6+18 = 84 of them.
   - The tenth state is "a check in flight" at the start of each cell only. Start::begin narrows the Box, waits until Mirror 1 shows Checking, holds the answers, then releases them all just before the act, and nothing takes an answer before the act. The check then resolves on the act's own takes.
   - idle_before is gone and idle_words is kept. When the set is unchanged, say_newly_idle returns without touching idle_words. The table's checked() reads every take through settlement, and passes for the first suppression, the creations and Roll Forward.
   - The round-4 regression test passes.
5. The oracle is table.rs idle(doc, rollback), its own copy built on rolled_back_rows, suppressed and repeats_nothing_for over tree_order. It does not call idle_repeats (grep finds no test use).
6. Inventory: I added &[id!(at_probe_slice)], ids!(at_probe_plain) and ids! (at_probe_spaced) to property_actions. the_table_holds_every_entry failed and named all three ("a box of property_actions has no entry").
7. Parts a-shaft and c-link, on the head and on the v0.34.3 tag program:
   - a-shaft: 28279.78 mm3 opened, 29374.939 mm3 with Hole 1 switched.
   - c-link: 20318.584 mm3 opened, 21323.893 mm3 with Cut 1 switched.
   - Head and tag agree on every number, including all 8 cross-reopens.
   - Saved bytes: head and tag identical for both opened and both switched files (4 of 4), and all 8 resaves identical to their source. The head's saves are also byte-identical to my first read's.

RUNS (release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4; real/user/sys in seconds)
- refresh::tests::seed_off, whole: 33 passed, 0 failed (308.70 / 1338.10 / 235.59).
- refresh::tests::health_table::notices: 7 passed (29.62 / 87.49 / 6.19).
- patterns:: combine:: recent tests::sources: 118 passed, 1 ignored (149.59 / 396.76 / 20.55).
- Probes with the inventory rule-out in: 11 passed, 3 failed (922.48 / 871.59 / 97.56). The 3 failures:
  - the inventory, failing as it should;
  - at_mirror_off, where my first version waited for a mask that never comes and hit its deadline; rerun without that wait: 1 passed (7.13 / 6.07 / 1.11);
  - at_two_parts_one_edit, my own wrong assertion from the first read (a name also appears in "Selected 2 objects: Mirror 1, Mirror 2"). Its checked() comparisons passed.
- Marks rule-out: 2 passed, 10 failed, as listed in item 3 (50.60 / 78.96 / 5.30).
- App build: 5.33 / 12.13 / 0.84.
- No health_table file changed between 147ebad7 and cc3b7aab, so the status modules were not run again.
- The engineer's app log supports 1,142 passed and 4 ignored (1135 + 0 + 2 + 5 passed; 2 + 1 + 1 + 0 ignored; 72 filtered out by the three skips). I did not run the whole app crate.

PROBES NOT RUN
- The whole app crate, the demos and the volume gate (as briefed).
- A second act on the real window while "(checking)" shows: as in the first read, the timing cannot be made there.
- Mirror 1 off with a second act inside a real mask: nothing is idle there, so it was not pursued.
- The other three parts (b-flange, auto-add, hole) on head and tag.
- No repeat runs of the marks rule-out to measure how often the Circular cell misses.

STATE AT END
- Worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA is detached at cc3b7aab and `git status --short` is empty. The probe file and every rule-out edit are removed.
- Every hidden app I started was quit and confirmed gone with pgrep. Nothing of mine is running.
- Logs and diffs are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAT: r2-*.log, r2-replay-*.txt, r2-parts.out, r2-reopen.out, ruleouts/r2-marks-and-inventory.diff, review_at-r2.rs.txt and saved/.
