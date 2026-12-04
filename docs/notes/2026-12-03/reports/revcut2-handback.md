# revcut2: Revolve Cut finds its part and asks for its axis; a cut that leaves two pieces says so; a commit copies the allocators (by-hand 8 findings 1 and 4; review I3 finding 8)

Engineer: Claude (Opus, high effort), the one who wrote Revolve Cut. Worktree
`.worktrees/v019`, branch `revcut2`, handed back at `ead93e2c` on 2026-12-03 at about
22:13. Brief: the two messages summarised in `rulings/by-hand-8-assignments.md`. **Not
merged: under decision N-101 it is reviewed on its branch first** (review K, part 2, in
`.worktrees/reviewB`, started at 22:16).

## The hand-back, as given

Can this be merged: Yes. Branch `revcut2` at ead93e2c, with `main` merged up to 866730b6.
The full gate ran one merge earlier, on 5ef69381: every target built, demos 34 of 34, 2,109
tests passed and 0 failed, the volume table as recorded (38 bodies). On ead93e2c itself I
rebuilt every target and reran the Revolve Cut, cut, features and picking tests (83 passed)
and v0.34.sh (passed). The whole suite, all demos and the volume table were not rerun on
that last merge.

**What the tester saw, repeated on the hidden window first:** all confirmed.
- With one drawn centreline and two projections, the sketch was counted as "3
  centrelines"; after the choice it was refused.
- A sketch with one projection took Line 4 as the axis without asking (53,744.9 mm3 on
  that file).

**Causes:**
1. v0.33.10 started treating a sketch with projected part edges as "supported". Extrude
   Cut's check was patched for that on `main`; Revolve Cut has a copy of the check that was
   not, so it demanded a Shift-selected part. Now one function, `Document::draft_cut`,
   chooses the part for both, and also uses the part the sketch's projections refer to.
2. `revolve_centrelines` counted projected part edges as centrelines. It now leaves them
   out (`Sketch::is_part_curve`); Revolve shares this code.
3. The engine only reported loose pieces for Union. A cut now reports `split_pieces`
   (pieces of the result against the stock). It shows in the status when the cut is made
   and in the Cut's panel for as long as it is true.
4. Reviewer's finding 8: `commit_extrusion` copied the rows but not the sketch's id
   counters. Now `adopt_staged` copies both together. Extrude Cut, Revolve Cut, `wrap_body`
   and Delete commit through it. Rib, Sweep, Loft, Revolve, Hole at points and Sketch
   Mirror do not prepare rows this way.

**Tests:**
- `app/src/features/cut_part_tests.rs`: six sketch setups x three ways of pressing x both
  commands give the same part or the same refusal; the projection rule for Revolve and
  Revolve Cut; the sheave; the pieces notice.
- `crates/model/src/revolve_cut_tests.rs`: an axis made fresh, then editing at once (fails
  without the fix with "Duplicate point 5."), Delete/Undo and reopen.

**On the window:** the sheave groove asks for its axis and gives 57,009.435 mm3. With the
rim set to 100, Cut 1 says the part is in 2 pieces. On the tester's sheave-rc2, the sketch
with one drawn centreline takes that line without asking. The sketch with only the
projection asks, and the cut is then refused as "removes no material" because the tester's
Cut 1 already made that groove.

**Left out:** the pieces notice for a Hole, and Reverse.

**Shared files I touched:** `deletion.rs` and `delete_plan.rs` (one line each),
`combine.rs`, `exact.rs`, `mesh_engine.rs`, `combination.rs`. `picking.rs` was untouched.

## The architect's note

No change under `vendor/`. The whole suite and every demo were last run one merge
earlier; they are run again on the merged tree at the merge.

## Second round, after review K (handed back at `df34329f`, about 23:06)

Can this be merged: Yes. Branch `revcut2` at df34329f, with `main` merged up to 0f1e370a.
Every target builds (`--no-run`).

**R1:** `draft_cut` now always cuts the part the profile meets. What the sketch refers to
only breaks a tie between parts the profile meets. A Shift-selected part, or the part the
sketch lies on, still comes first.
- The new test `crates/model/src/revolve_cut_tests.rs`
  `references::the_part_the_profile_meets_is_cut_and_a_reference_only_breaks_a_tie` covers
  your six cases, for Extrude Cut and Revolve Cut. Each expected result is written from
  your corrected rule.
- The case from R1 (profile over B, dimension to A) now cuts B.

**R2:** `edit_on_part` stays apart for its one row. That row goes through `change()`, which
a whole-row commit would skip: it carries the sketch's motion and Revolve's check of what
touches its axis. Its ids now go through `adopt_allocators`, the half of `adopt_staged`
that both share.

**Checks, run before the last two merges of `main`:** model tests and the app's `features`
tests (37) pass. v0.34 and the nine Extrude Cut demos (10) pass. After the final merge only
the `revolve_cut` model tests were rerun (8 passed).

**Shared file I touched:** `references.rs`.

Held for the same reviewer again (review K).

**Reviewed again before its merge** (review K, 23:06 to 23:41): clean, every volume the
hand figure, every refusal's words true; the probes not run the first time were run. It
named the one conflict the merge would have (with the sketch's repairs, in
`build_snapshot`) and which side to keep. Left as known: a cut reaches only the one
part; an ordinary drawn line is taken as the axis without a question when it is the only
one; one refusal's words (the profile on the far side of the axis).

**Merged by the architect on 2026-12-04 at 00:04** (`2a73c79c`), the conflict resolved as
the reviewer said: the two allocator lines and `adopt_staged`/`adopt_allocators` kept, the
removed field and its function dropped.
