# `close1`, sixth round (the fresh engineer's third): decision N-181

To the engineer of `close1`, resumed in /Users/edwardtan/git/solid-new/.worktrees/v015 ,
branch `close1` at `89561224`. The rules of `close1-brief-4.md` and the two added in my
message of 12:57 (a run of more than a minute is a task you can stop; "stand still" at
about 16:00) bind as before, every one.

## What came back

Review AK's second read of `89561224`: **not clean, on one finding**, and again it is
my rule, not your code. Everything you built for N-177 it confirms: AK-1 and S1 to S5
repaired word for word on the window; (a) and both arms of (b) ask the solver nothing
(22 chains at every edge of the swing: the corner saved where the cue said, no other
corner moved); (d)'s words true over 1112540 closes; your five rule-out counts
reproduced to the figure; nothing of the earlier rounds undone. Your hand-back (1048
passed, 34 demos, 3 and 7) is received.

Read first, both on `main` in /Users/edwardtan/git/solid-new :
`docs/notes/2026-12-07/review-ak-close1.md`, the part headed "Second read" (AK-2, its
table, and "The class, as the coordinator asked it"), and **decision N-181** in
`docs/DECISIONS.md`, which amends N-168 (3) and N-177 (c). The reviewer's probes:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/hz2/app/src/sketch_tools/
rak_tests.rs (`rak2_lean`, `rak2_c_lever`), its window scripts `act/lean-*.act`, its
parts `parts2/window-lean-*.solid`.

**AK-2.** Line from the origin; `30 0`; `40 93` (a wall leaning in 3 degrees);
`27.907 180` (the top, to three decimals); closed. Typed in full, 0.00044 mm off the
axis: (c) answers. The receipt: "The length of Line 2, 40 mm, follows from the close
and was not added": `trade` takes the 40 because it "runs back" by its lean (2.09 mm)
and is the longest. The two upper corners are saved 0.0084 mm off (the hair over sin 3
degrees); from a free start all four corners move 0.0042, the first included, unsaid
(your own check flags it in the reviewer's harness). Length 1 from 30 to 32 then makes
the part 78.1 mm high.

## What to build (N-181)

1. **The pick** (`trade`). A typed length can give way only where its side runs back
   across the closing axis by at least as much as it runs along it. Of the typed
   lengths not parallel to the closing side, leave out those whose run across the axis
   is less than their run along it; "the first of them" (which says which way is
   forward) is the first of those that remain; of those that run back, the longest, the
   later of two equal, as today. Where none is left: what the code does today where no
   typed length runs back.
2. **(c)** in `close_square`. Square already for a hair only where the last corner is
   tied to nothing, the chain is typed in full, **the pick of 1 finds a length, and
   what the solver is then asked for, the hair times that side's length over its run
   across the axis, reads as nothing**. Otherwise (d). The cue and the commit ask
   **one function** for the pick (the cue has no solve: the pick must be read from the
   chain's own record, and a test holds the two to one answer over every cell).
3. **The check over every cell**, tightened to the claim as it now stands: at a close
   no corner is saved farther than reads as nothing from where it was drawn, except
   the last corner moved alone under (b), which is said. No exception any more for a
   corner that follows a named length. If an older cell fails the tightened check,
   **stop and tell me which, before changing its expectation**.

**Cells** (each by the saved document, the cue and the receipt word for word):
- Every row of the reviewer's table, from the origin and from a free start, by Return
  and by a click, with the edit after (Length 1 two longer): `30 0`, `40 93`,
  `27.907 180` and with `27.9066` (Line 3 follows; every corner as drawn to what reads
  as nothing; then (32, 0) (29.907, 39.945) (0, 39.945)); with `27.91` (not squared,
  as today); `30 0`, `40 100`, `23.054 180`; the walls at 91 and 87 degrees and the
  wide one (as today); the two triangles (no length can give way: not squared, "less
  than 0.001 mm off vertical", nothing moves); `20 0`, `10 90`, `20.0004 180` (as
  today).
- A side at exactly 45 degrees to the closing axis (it may give way; 2's measure
  decides) and one just short of it (left out).
- A hair that 2's measure refuses on a side that 1 keeps (for example a side at 50
  degrees with a hair of 0.0004).
- **1 out fails cells; 2's measure out fails cells; the tightened check fails when
  AK-2 is put back.**
- **Every cell of the older tables whose answer changes under 1** (the 236, the
  diagonals, the L): shown old and new in the hand-back. If one changes and N-181 does
  not plainly require it, ask me before you take the new value.

**The changelog and the code's comment**, the changelog as a commit of its own: "by
less than 0.0005 mm" and "so that nothing has a freedom to slide with" made true (the
length that gives way is the freedom; it runs back; what a corner can move by); the
leaning wall with its figures, before and after; every quoted sentence and number one
you ran.

**Not in this round** (N-181 lists them for the known problems): a close by a click
says what it left unsquared or moved only in the cue; "was not squared" does not say
what to do next.

If 1 or 2 cannot be read where `close_square` is asked, or a case of yours has no
answer, **ask me in one line before building**.

## Order, done, hand-back

As before: code and cells first, **the head's hash in one line the moment it is
committed**; then the changelog's hash; then the rule-outs, the window (AK-2 by the
reviewer's four scripts: the cue, the receipt, the saved corners, the edit after) and
the whole runs on the final head, each as a task you can stop: the app's whole crate,
the 34 demos, the model's two file tests. Hand back in at most 250 words, **Can this
be merged** first.

This is your third round on this class; under AGENTS.md a fourth would go to another
engineer. That is the rule's count and no judgement: all three faults were in my
rulings and you built each as ruled.
