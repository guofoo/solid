# Review AX, a second look: `savehand1` after its last round, read on a trial merge with `main`

For the reviewer of `savehand1` (review AX). Your first read was clean by N-101 with one
regression to repair before the merge; this look is at what changed since, on the tree
that would land.

---

**Where.** Your worktree, /Users/edwardtan/git/solid-new/.worktrees/v017, is now on a
branch `trial/savehand1` at `2c090f21`: a trial merge, made by the architect, of the
engineer's head `1a612247` into `main` as it is now (`197afee8`). It merged without a
conflict. `main` holds two branches your first read did not see: `smalls2` (the status
bar's mechanism: a notice whole in its panel, at most three lines of the bar, the hint
fitted), which the engineer merged and built on; and `approx1` (a failed fillet or
chamfer is shown the same by every route), which the engineer's head does not hold and
which meets it only in this trial. You change no tracked file and commit nothing; the
trial is not `main`.

**The same rules as your first prompt bind you**, every one (your worktree and report
folder only; four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every
cargo command; offline; one heavy run at a time; the app only hidden with `--remote`, a
file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, stopped with `quit` and
confirmed gone; `solid --help`, a bare `solid` or an unknown flag opens a real window on
the owner's screen: never; never `kill` or `pkill`; never press Open, Import STEP, Save
As or an Export in a window, and never Save a document that has no path; never type
`patch`; a rule-out only in a private copy with a target folder of its own).

**Read first:**
- your report as kept, and the ruling on it:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-ax-savehand1.md , decisions
  N-307 and N-312 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md
- the round's message:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-13/savehand1-last-round-message.txt
- the engineer's hand-back:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-13/savehand1-last-round-handback-codex.md
  (its logs: /private/tmp/claude-501/s/283008210176/scratchpad/codex/savehand1/ , the
  files named `last-*`; read, do not change)

**What I want to know, in this order:**

1. **The regression is gone, and held.** With a Line chain and with a Path chain in hand
   and the pointer left over the view, Cmd-S on a hidden window of the trial tree: the bar
   says what was saved and what was not (seven trials each, as you ran them). The cell
   that holds it fails with the cause put back.

2. **One bar.** The engineer's own bar is out whole (`write_bar`, `show_message`,
   `EditStatus::save_in_hand`, `status_bar`, `status_space`, the fixed height, the
   negative padding, a line cap of its own): show it by search. Nothing of `smalls2`'s
   mechanism was changed to make room: compare `app/src/refresh.rs`, `layout.rs` and
   `fields.rs` on `1a612247` with both parents of its merge, hunk by hunk. Run
   `refresh::tests::bar_fit` whole. At 640, 900 and 1320 wide, a Save with work in hand
   in three tools of your choice: is any Save sentence cut, does the bar hold to three
   lines, is the hint in its place afterwards?

3. **88 of 265 cells changed: words only?** By script, between `1cd889f2` and `1a612247`
   (`app/src/visit/tests/savehand/cells.txt`): no cell's outcome changed (what Save
   wrote, what stayed in hand, what the file holds, what Undo does); only the words on
   the bar. Then the kinds of change the engineer names (the picker's cue back after
   Save, units in a form's receipt, "Release the mouse button to save"): four cells of
   each read off a hidden window.

4. **The picker's cue after Save**, by the shared function: for three pickers (one of
   them Sketch on Face, where you found it), the cue before Save, the bar after Save, the
   tool still in hand, the next click taken by it.

5. **`demos/v0.33.sh`** and the two things listed as on v0.34.4 (the Hole button not
   shown as in hand; "Click a part or sketch to select it" said while Hole 1 is
   selected): the same on the frozen build
   (/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/)? If the branch made
   either, that is a finding.

6. **Where the two branches meet** (only this trial holds both). The link of `approx1`'s
   table with its Fillet typed to 5.5 (failed, 20318.584 on screen), then a tool in hand
   with work in it (a sketch entered and a line begun; an Edges visit on the failed
   Fillet), then Cmd-S: the receipt is Save's, the failure is still on its row and in its
   panel, the file reopened shows the same failure and the same size. And the other way:
   a Save with work in hand, then the radius typed to 5.5: no rough body with "about".
   `refresh::tests::approx1` and `visit::tests::savehand` both run whole on the trial
   tree; the guard `routes_come_from_the_code_s_list` passes (the engineer changed the
   payload of `FileResult::Saved`).

7. **The four rule-outs** of the hand-back (the cue, the units, the drag's words, the
   receipt kept when a build answers at once): each put back in a private copy, which
   cells fail.

8. **One step to the side**, yours to choose, and said: something this round could have
   broken that no cell holds.

9. **The record:** the branch's piece of the changelog under
   `## v0.34.5 (in work, untagged)` against what you measured; `first_save.txt` (262
   requests for a file name, three blocked drags) against the law's rule 1.

**Runs** (yours to choose beyond these; say what you ran with counts and seconds): the
app's test binary built whole on the trial tree (`--no-run`); `visit::tests::savehand`,
`refresh::tests::bar_fit`, `refresh::tests::approx1`, the app's source guards; demos
v0.33, v0.34 and one of your choice by `tools/gate/demos.sh`. Not the app's whole crate
(the engineer ran it on `1a612247`: 1,311 passed; the architect runs it on the merged
tree) and not the other demos.

**Your answer:** the first line is "Clean by N-101" or "Not clean" and which (a loss of
work, a wrong part, a wrong number, a red test). Then findings in order of weight, each
with steps a person can follow; then what you checked and what it showed; then every
probe above that you did not run, by number. At most 450 words in the final message; the
whole report as `report-2.md` in your report folder, the evidence beside it in `look2/`.
The worktree on `trial/savehand1` at `2c090f21` and clean, every hidden window confirmed
gone, nothing of yours running.
