# `status1`: the repair of review AI's findings, decision N-159 (hand-back in hand at 05:05; head `c5cd124c`)

From the engineer of `status1` (`a349875a26b274747`, `.worktrees/v018`).

**Can this be merged:** yes, for review of the delta. Head is `c5cd124c` on `status1`.
The commits since `63259ed6` are d973ea24, 1c30317e, ce31ef25 and c5cd124c. The last one
changes only one test and the changelog.

**Finding 1, cause (trace r20, enc.solid):**
- After Unsuppress, `nested_builds.pending` held 18 rows, which got their exact final
  nested answers 0.5 to 12 s apart. `root_builds.pending` held Cut 4 until its exact
  display answer at +33 s.
- The old `settled()` became true only at +67.7 s, with Extrude 6's answer. The Mirrors'
  counts had come from their own exact nested answers, at +3.0 s and +4.8 s.

**Failing on 63259ed6 (r21, r22):**
- With the gate holding the long build, the long cell has 30 faults: the Mirrors' counts
  are shown by the tree but not said, and the rename later says "Renamed to Renamed row.
  Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut".
- N-139 case 3 ("Hole 1 (5 of 5)") is not said.
- A hidden part gets "Showing Box 1" in 14 of 14 orders. The old round passed because it
  hid the Box, which hides nothing.
- The Hide column fails 3 of 46 cells.

**Window, ce31ef25, hidden window:**
- n1x: the counts appear in the tree and the status in the same 0.4 s sample.
- n1y: Mirror 1 at +0.4 s and Mirror 2 at +0.7 s, each in tree and status together. A
  rename 5 s later says only "Renamed to Sketch Z", through +80 s.

**Sketch and question rule:** the old `editing` filter is gone and no test depended on
it. I left the discard prompt out of the rule, because
`a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard` expects
the failure on the bar while New's prompt stands. That is yours to rule on.

**Runs, ce31ef25:**
- App crate: 1028 passed, 0 failed.
- Demos: 34 passed, 0 did not.
- Model tests: 3 and 7 passed.
- On c5cd124c: the two named-cell tests pass (r34).

**Each piece out, ce31ef25, long cells one order each:**
- Every part: 568 cells, 232 with faults.
- True claim: 568 cells, 53 with faults.
- Settled notice: 571 cells, 9 with faults, plus all three long cells.
- Edit compose: 0 faults, so the old cells could not see it. The new check (status
  before any answer) on c5cd124c gives 11 faults each for findings 1, 2 and 3, and 0
  with the piece in.

**lone-draft60:** the body shown is `draft_preview`, the profile extruded straight to
its height with no draft, shown as the failed row's repair preview.

**Earlier on 63259ed6:** crate 1025 passed, demos 34 passed, model 3 and 7.

Logs are in `status1/` in the scratchpad.

## The architect's reading (05:07 by the clock)

- The cause of finding 1 is found and it is what N-159 supposed: `settled()` waited
  for every pending build (the last at +67.7 s), while the Mirrors' counts were on the
  tree at +3.0 and +4.8 s. The rule built is the tree's: the window's two runs show the
  counts in the tree and the status in the same sample, and a rename 5 s later gets
  only its own receipt.
- The fourth piece (the status made after an edit, before any answer) had no cell that
  could see it; it has one now, failing 11 with the piece out.
- **One thing left to me, ruled as decision N-163**: New's discard prompt is a question
  like Delete's; while it stands the bar keeps it and a failure waits. Sent to the
  engineer as one commit on top; the reviewer reads it last.
- The delta is eleven files, 378 lines in and 115 out, in the app only; a trial merge
  with `main` (which now holds `solver1` and `sketch10`) is clean in text. The app's
  whole crate was run on `ce31ef25`; the head changes one test and the changelog.
  `status1` does not hold `main`'s last two merges: after the review it merges `main`,
  and the app's crate is run on that head before I merge.
- Reviewer AI's delta started at 05:07 at `c5cd124c` (`review-ai-brief-2.md`,
  `.worktrees/v016`).

## The N-163 commit (`ba4de566`, 05:14) and its hand-back (in hand at 06:27 by the clock)

**Can this be merged:** yes. The N-163 change is one commit, `ba4de566`, on top of
`c5cd124c`. It also carries the changelog sentence.

**The test** (`a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard`):
- **Old expectation:** the bar contained "outside its named face" while New's question
  stood.
- **New expectation:** the bar reads exactly "This document has unsaved changes. Click
  New again to discard them". The tree marks Hole 1 failed, and the second New still
  discards.

**New table:** `new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order` has
22 cells. Each is Chamfer 15 arriving in 11 orders, with the question then answered by
New or ended by Hide; after Hide settles, its receipt says "Chamfer 1 failed".

**With the rule out (r37):** the old test fails ("... discard them. Hole 1 failed. The
hole entry is outside its named face"), and the table has 165 faults.

**Runs on ba4de566:** the app's crate passed 1029, 0 failed. The two demos that press
New (v0.1, v0.1.1-checks) passed 2, 0 did not.

*My reading:* one line of `health.rs` (`|| self.confirm_discard.is_some()`), which is
New's, Open's and Close's question alike. The hash went to reviewer AI at 05:15, to be
read last; Open's and Close's question are probed through the tests only (Open on a
window raises a system dialog).
