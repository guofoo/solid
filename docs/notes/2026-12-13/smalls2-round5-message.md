# `smalls2`, round 5 (small): the message to the engineer (Opus), 2026-12-13

Decision N-301, after review AS's third read of `b976d2ff` (clean by N-101).

---

Round 5 of `smalls2`, small, on top of `b976d2ff`, same branch, same worktree, same rules.
Review AS's third read is **clean by N-101**: no loss of work, no wrong part or number, no
red test; each of your five repairs fails on content with its change out (the hint's cell,
3, 2 and 11 of 18, the doubled failure); the ink is on the tag's rows; the view, the
camera and 18 picks are unchanged under the painted lines; 96 `refgone` volumes equal to
`main`'s; six parts' saves equal to v0.34.4's; 39 volumes. Read it:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-as-smalls2-third-read.md .
Decision N-301 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md rules its other
findings. The branch merges after this round; it is three things.

## 1. `says_failure` takes too much off the bar (repair now)

After Return in Edges on `s9-lostplus4` the failure is on the bar once, as asked. But the
repair drops the sole cause's whole `part_sentence`, and with it "Showing Mirror 1" and
the counts of what waits: at any width (the reviewer tried 2400) the bar no longer says
which body the view shows, where the tag said it and where an unchanged Return and Fit
still say it. **Ruled: only what the receipt has already said is left out.** The failure's
own clause goes; "Showing <row>" and the waiting counts stay, once. The cell that counts
the failure asserts the whole bar: the failure once, "Showing Mirror 1" once. A second
cell for a state with something waiting behind the failure, if this build can make one
from that part; say if it cannot. Rule-out: with your round 4 `says_failure` back, the
cell fails on the missing "Showing".

## 2. The record

- `git merge main` first: `main` holds v0.34.4 as tagged today. Your piece goes under a
  heading `## v0.34.5 (in work, untagged)` above `## v0.34.4: repairs (2026-12-13)`
  (another branch may add that heading before you merge again: I resolve that at the
  merge). **v0.34.4's entry is left exactly as `main` has it.**
- The reviewer: "Changelog also overstates rename visibility." Find the sentence (a rename
  of 300 words shows three lines ending in "…" on the bar; the name's field holds all of
  it) and make it say what the bar does.
- Under your piece, **"Known, not repaired"**, each in a sentence with the steps to see
  it, from the review:
  - the fit goes stale: at 640 wide, Save shows "Saved…" beside a whole hint until the
    window is widened and narrowed again; at 900, a row's "There is more" becomes its
    three missed copies after a resize to 1320 and back (`refit_status` uses the width the
    last hint left; `fit_hint` then measures the shortened text);
  - at 640, a hover over the part and away puts a notice back cut in its middle
    (`part_hover` restores the text without the notice's pieces);
  - at 640 a rename of 300 words is painted over Roll Back and part of the Y field, and a
    click there goes through the text to the field (accepted, N-277);
  - a part reopened and its failed Fillet selected at once: the bar keeps "beside an edge"
    after the panel names the line, until the row is selected again;
  - a rename ended by a click on another row is made, and the bar says only "Selected
    Sketch 1". Say whether v0.34.4's build does the same (the build is
    /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/solid): if this branch
    changed it, that is a fourth item for this round; if not, it is listed.
  - no smallest size is set for the window.

## 3. Not yours

**The first two of that list are the bar's fit again, and this was that class's fourth
round: by the project's rule they go to a fresh engineer, after the merge, briefed from the
reviewer's report.** Do not repair them here. If you know something about `refit_status`
or `part_hover` that the reviewer's two sentences do not say, put it in your hand-back in
three lines: it goes into that brief.

## Runs, on the final head (four threads; one heavy run at a time)

`edge_edit::` whole and `refresh::tests::bar_fit`, `notices`, `seed_off` while you work.
On the final head: **the app's whole crate** (the sentence you change feeds the three
status modules); the thirteen demos that read the status. Not the model's or the engine's
crates (nothing of theirs changes), not the volumes.

## Hand back

At most 250 words: item 1 with its cells and the rule-out's count; the changelog's
corrected sentence, quoted; the answer on the rename's receipt against the tag; your three
lines for the next engineer; the runs with counts and real/user/sys seconds; what you did
not run; the head; the tree clean and nothing of yours running.
