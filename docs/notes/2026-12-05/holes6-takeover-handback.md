# holes6, the takeover: hand-back at `66fa1411` (received 18:50)

From the Claude engineer that took `holes6` over at 13:04 (brief:
`holes6-takeover-brief.md`). It ran nothing between 15:20 and 17:50 and was resumed
by the architect with what was left (the README's state at 17:54).

## The hand-back, as received

**Can this be merged: Yes.** The head is 66fa1411 and holds `main` through 167d98c5. Every run listed below passes on 6f960fdb; the last merge into 66fa1411 brought in notes only.

**Commits after 8bcd35f9:**
- a50cb05a: finding 1.
- efab90f9: finding 3.
- eb11b567: finding 2.
- 7d0e9454: merge of main with kernel2. It merged cleanly and no Hole table moved.
- 0930b192: merge of cpaxis; 3f4ee3b1 repairs what that merge broke.
- 2986d65f: merge of main, notes only.
- c211c5f6: merge of fillet2; 6f960fdb repairs the timing table after it.
- 66fa1411: merge of main, notes only.

**Finding 1.**
- **Cause:** a pocket wall within reach of the mirrored copy at x=−6 left the analytic check without an answer, so it fell back to a Boolean of the stock less the drill at −7. That drill touches the wall along a line, so the kernel could not build a closed solid, and the facet fallback answered "nothing removed".
- **Rule as built:** `hole_copies/section.rs` measures what the copy removes, layer by layer on its cross-section, against all the earlier drills near it together. The allowance is still 0.0005 mm3.
- **Table:** `hole_copies/two_cuts.rs`, from 6 kinds of what the copy lies over, 4 ways it lies there and 5 repeats: 121 cells.
- **With the repair out:** 17 cells fail. They are DrillAndPocket Sliver ×4 and Tenth ×4, TwoDrillsAndPocket WhollyInside ×4 and Tenth ×4, and the reviewer's part.
- **Reviewer's part now:** "10 of 12 holes cut", built exact at 62682.333 against 62682.333 by hand. The two holes left out are named as landing in the pocket's opening.

**Findings 2 to 4.**
- **2:** the receipt invariant now runs for every document. What stopped it was a file operation in progress, not the path. Put back, its test fails.
- **3:** Save's "Saved ..." now stands and the notice follows it. With the repair out, Save's case fails; Undo and Redo already held.
- **4:** there was already one writer. The missing stop was the probe's 70-character cut. No commit.

**Conflicts with cpaxis:**
- **`bindings.rs`:** holes6 records the row's count; cpaxis then places the result in its pose. I kept both, in that order.
- **`repeat.rs`:** I kept both holes6's row layout and cpaxis's placed Hole input.
- **`app/patterns.rs`:** I kept cpaxis's path, where the axis is never a default.
- **The 14:52 demo failures:** v0.7 and v0.11 pressed "Y axis" before the waiting press had opened the question; they now wait for the button. v0.20 expected "Circular Pattern 1" without holes6's "(6 of 6 cut)". All three pass now.
- **Timing table:** it now answers Circular's axis question with Y.

**Conflicts with fillet2:**
- **`finish.rs`:** holes6 had moved two functions out and fillet2 had removed a third with its caller; none are used now.
- **`mesh_engine.rs`:** both conditions kept.
- **`combine.rs`:** fillet2's names for a nested Fillet or Chamfer moved into holes6's one place, `Document::nested_body_recipe`.
- **Timing table:** 39 of 612 cells failed only on fillet2's new refusal sentences. The table now accepts only fillet2's three refusal forms, for its own tool and size.

**Tables after the merges:** the timing table's 612 cells, cpaxis's 220, `reference_kinds` and the nested part at 42229.916 all pass, and so does `two_cuts`.

**Runs on 6f960fdb:**
- Build of every target: passed.
- Engine: 444 passed.
- Model's five suites: 92 passed.
- App crate: 919 passed, 0 failed, 2 ignored.
- Volumes: 39 compared, all as recorded.
- Demos: 34 passed, 0 did not.

**44 Circular Pattern files (on 3f4ee3b1):**
- All 44 saved with the same bytes as on cpaxis's build. 35 match it exactly.
- The other 9 are holes6's own changes: labels now show counts, the two terrace-one files are at reviewer R's 47796.602, and four files are now exact at their hand figures.

**What is left:**
- fillet2's own model tests outside the five suites were not run.
- The 44-file sweep was not repeated after fillet2.
- The stated error of a body that is not exact runs up to 4% short when two drills touch.

## The architect's reading

- **It goes to reviewer R for a fifth read** (`review-r-replay5-brief.md`), who found
  the wrong count and wrote none of this.
- **The hand figure differs from the reviewer's.** Reviewer R's fourth read gives
  63200 − 5·A = 62682.31 for the part with every nominal drill; the engineer's cell
  holds 62682.333 "against 62682.333 by hand". Two hundredths of a cubic millimetre
  is far above the 0.0005 allowance and above what the lever's cells are held to, so
  one of the two hand figures is wrong, or they are figures of two different parts.
  The reviewer settles it with its own working.
- **"Layer by layer on its cross-section" is a measure that has to be shown exact or
  bounded.** The old fault was a fallback that answered "nothing removed" when the
  exact route had no answer. The question for the review is what this measure
  answers at its own limits: a copy whose removal is near the allowance, a copy
  that is not parallel to the earlier cuts, a blind copy whose floor lies in an
  earlier cut, and what happens when it has no answer.
- **The last line of "what is left" is a number a person reads**: "the stated error
  of a body that is not exact runs up to 4% short when two drills touch". If the
  window states a bound and the truth lies outside it, that is of the kind that
  holds a merge unless `main` says the same today. The reviewer says which.
- **The timing table's 39 cells** (`6f960fdb`): the table now accepts a Fillet's or a
  Chamfer's refusal by its form (a width sentence, "The exact kernel reports that
  the ...", "The triangle model could not verify the ..."). `main` is about to take
  `fillet2`'s follow-up (`6f0e1412`), which cuts the kernel's trailing status from
  such sentences and adds a fourth form ("The exact kernel could not make this 3 mm
  fillet."). A trial merge of the two is clean in text; whether a cell reads the
  fourth form is known only by running it. When `main` holds the follow-up the
  engineer merges `main` once more and runs the app's crate, before the merged-tree
  check and not in it.
- **Finding 4 without a commit**: the reviewer says whether its probe's cut explains
  what it saw.
- **The demos changed** (v0.7, v0.11, v0.20, and v0.26 in the merge): a demo is the
  regression net, so each change is read: is it a wait for something a person also
  waits for, or an expectation moved to fit?

## After the hand-back: `fillet2`'s follow-up taken in, head `ff15c1f4` (19:32)

Asked at 18:55 not to wait for `main` and to merge the branch `fillet2` itself. As
received:

holes6 has taken fillet2's follow-up (6f0e1412). The new head is ff15c1f4, and every run passed.
- The merge was clean. It touched only fillet2's files: finish_refusal.rs, the CHANGELOG, and lever_fillet with its words.rs and the hair file.
- Timing table (ff15c1f4): it now also accepts "The exact kernel could not make this {size}." for its own tool and size. Any sentence carrying "Error:", "status" and a number, or a type name with :: or _ (fillet2's words.rs predicate) fails it; a new test shows those failing.
- Cells that moved: none failed. I did not log the sentences, so whether a cell moved between accepted forms was not measured.
- Runs:
  - Every target built.
  - Engine: 445 passed.
  - hole_copies 29 and lever_fillet 17 passed.
  - App crate: 920 passed, 0 failed, 2 ignored, including the 612-cell table and the pattern tables.

Reviewer R was told of the new head at 19:33 and reads the two commits (`54c05e0c`,
`ff15c1f4`) at the end of its read; its verdict is for `ff15c1f4`.

## A test on the clock, found by `delete4`'s engineer and repaired: head `770d6065` (21:20)

`delete4`'s engineer, running the model's whole crate on a head that holds `holes6`,
saw `review_h_ring_counts` fail where reviewer R's run had passed it. Sent to this
engineer at 20:52. As received:

holes6: the 100-hole ring test is repaired; the new head is 770d6065.
- What decides it: the first answer's 5 s CPU allowance. holes6's exact/parallel.rs (754809fe) cuts a row's parallel drills as one extruded union, so the ring's exact body costs about 5 s: exact when the machine is quiet, approximate when it is busy. main costs 20 to 26 s, so it is always approximate there. Exact body 54089.135 = hand figure 54089.135, 100(πr² − L(2R·sin(π/100))).
- Before the repair: 4 of 4 direct runs failed (exact). After: 10 of 10 pass. The test now takes the display worker's final answer for both rings.
- Kin: 13 other `!exact` assertions, none turned. The 8/6/2-hole cases assert `exact` on a first answer; not turned, not changed.
- Runs: hole_copies 29, holes_from_planes 19, patterns 30, review_h_grid 2, review_h_ring 2, sketch_holes 12; all pass.

The architect's reading: the product is right and better (a ring of 100 overlapping
holes is now exact at its hand figure, four to five times cheaper than on `main`);
the test asked the first answer, which the rules forbid for exactly this reason. One
commit, one test file. `delete4` took it in (`ac7ef2f7`) and its reviewer (AA) reads
the commit and works the hand figure as its step 9. The other tests that assert
`exact` on a first answer (the 8, 6 and 2-hole cases here; `finalexact-brief.md` has
the rest) are the next batch's.
