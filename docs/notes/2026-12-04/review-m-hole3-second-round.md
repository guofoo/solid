Clean: no loss of work and no wrong part or number confirmed on `hole3` at 5c6da230. N1 is repaired, on the test and on the hidden window. Every count I checked matches the holes built and the hand figures: the designer's cases, another row's hole, the order of coinciding copies, a Mirror of a pattern. The three faults I put back are each caught.

# Review M, fifth part: `hole3` again (5c6da230), before it merges

Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, detached at 5c6da230. Start 20:38:15 PST.
Probes in /private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes:
- `zzm_h3_r2.rs`: my N1 channel cases (T1 to T4) and this round's cases; built in `b2/src`, a copy of this commit with its own target; documents written to `h32/docs/`.
- `h3_window.py`: the same documents on the hidden window.
- `h32_mutate.py`: faults put back in `b2/src`.
- `zzm_saved_parts.rs`: every saved part.

Logs in `h32/`.

## N1, by my probes: repaired
- T1, a Hole Blind 3 on a channel's floor mirrored across the Top plane onto the ceiling: 55924.6018 = 56000 - 2 x pi 2^2 x 3, nothing left out. On the window: "Mirror 1", not failed, 55924.602.
- T4, turned 180° about Z: the same; on the window "Circular Pattern 1", 55924.602.
- T3, the control by hand: 55924.6018.
- T2, the floor hole patterned along its own axis by 2: fails "lands where Hole 1 has already cut, and removes nothing more". True: by the rule, a copy over its seed's own face drills from that face, so it is the seed's cut.

## The two shortcuts (read in `crates/engine/src/bindings.rs` `land`, about line 1168, and `hole_copies.rs` `same_cut`, `cut_box`)
- **`same_cut`** compares two entries of one row only, which share one drill and one seat (one Hole's spec), so a larger diameter, a counterbore on a plain seed, or a tapped hole on a simple one cannot meet in it. Holes of other rows are in the stock, and a copy is measured against the stock in the first pass (`removes_on`).
- **Off the axis by 1e-6, 1e-3, 0.1 mm** (Linear 2 by that spacing, d 4 Through, 10 thick):
  - 1e-6: `same_cut` holds (starts within 1e-6); the row fails "its copy ... lands where Hole 1 has already cut, and removes nothing more". The copy would shave 0.00004 mm3, under the 0.0005 mm3 the measured words allow, but these words carry no tolerance because the copy was not measured.
  - 1e-3: measured; both cut; 59874.2963 = hand (a sliver of 0.040 mm3).
  - 0.1: both cut; 59870.3367 = hand.
  - A sliver is never called nothing when it is above the tolerance, for any hole that fits a hand. In principle 1e-6 off on a cut 100 across and 1000 long is 0.1 mm3, said to be nothing without measuring. That case is not run, and a pattern spacing of a micron is not design.
- **The box test**: the box is the drill's own box (from its beginning to its end, Through All to past the stock's far side, widened by the larger of the drill's and the seat's radius across the axis). It is a box around the cut, so "boxes apart" proves "cuts apart"; boxes that meet are measured (two exact builds). The one gap I see: a seat deeper than a Blind drill would stick out of the box. Not built.
- **A copy in ANOTHER row's hole, no earlier copy near** (Hole A d 6 Through at x 40, the seed d 4 at x 0, Linear 3 by 20): copy 3 is left out "lands in Hole 1, an opening already there, and removes nothing (under 0.0005 mm3, measured with the drill that cuts)". Through All 59465.9292 and Blind 6 59566.4602, each = hand. On the window: "Linear Pattern 1 (2 of 3 cut)" with those words, 59566.46. Hole A made d 3: copy 3 comes back and cuts the annulus (Through 59623.0089, Blind 59745.5310 = hand; on the window "Linear Pattern 1" with no count). It is measured against the body, in the first pass, before the order and the boxes are reached.

## Order
- O1, a hole across a plate's width (from the +x side, Through All), Circular Pattern of 4 about Y: the copy at 180° is the seed's line, the copies at 90° and 270° are one other line.
  - Built 34534.7022 = 36000 - 2 x pi 4 x 60 + 16 x 2^3 / 3 (two crossing bores), each = hand.
  - The window: "Circular Pattern 1 (2 of 4 cut). ... The copy turned 180° lands where Hole 1 has already cut ... The copy turned 270° lands where the copy turned 90° has already cut ...". The later one is left out each time, and copy 4 is named against copy 2, not the seed: true.
  - The plate made 60 x 10 x 40: 22786.0296 = hand, the same two left out (the lines are still two).
- O2, a grid whose second row is the first shifted by one: the document refuses a grid whose two directions are the same axis, so it cannot be made. Not run.
- O3, a Mirror across x = 0 of a pattern at -20, 0, 20: every mirrored copy lands on the pattern. "Mirror 1 (failed)", "makes nothing: none of its 3 copies cuts: the first, Hole copy 4, lands where Hole copy 3 has already cut": true (the seed at -20 mirrors to 20, which is copy 3); the part keeps three holes, 59623.009 = hand. Shifted to -25, -5, 15 (mirrors to 25, 5, -15): all six cut, 59246.0178 = hand; the window "Mirror 1".
- A left-out copy comes back when the part changes so that it cuts (X with Hole A made smaller: above).

## Faults put back by my hand (in `b2/src`; the model's hole tests and my `zzm_h3_r2`)
| Fault | Caught by |
| --- | --- |
| The old `inside_cut` back in place of the measure (and the boxes and the measuring off) | 2 tests: the new inside-face test 14 of 26 cells, the hub table 8 of 39 (the author's numbers) |
| `same_cut` "the same" for any two cuts on one axis line (either direction, any start or depth) | 3 tests: 14 of 26 and 21 of 39 cells, and "a copy left out cuts again when the part changes under it" |
| The box test always "apart" (so nothing is measured against earlier copies) | 1 test: the hub table, 8 of 39. My O1 then builds the right volume with nothing left out, so the row would say "4 of 4 cut" for two bores |
All three are caught. With the old `inside_cut`, my T1 and T4 fail again ("lands where Hole 1 has already cut").

## Every saved part again
53 files, every visible root built exact, with its history: 264 lines on this commit (built in `b2/src`) against the 264 of `main` (`m/src`, from the last round). 261 are the same to the third decimal. The 3 that differ are the cover's Mirror 3 (`cover-fresh.solid`, `cover-fresh-hole-timeout.solid` twice), failed on both, in the repair's words. The same lines as the branch's previous commit (no line changed this round). No saved part builds a different volume or a different count.

## Gates on this commit
- `tools/gate/demos.sh`, every demo: "demos: 34 passed, 0 did not" (674 s).
- `cargo test --release --offline -p solid-model`: 716 passed, 0 failed, 1,347 s of wall time (22.5 minutes, with the demos, my builds in `b2/src` and the machine's other users running); `hole_copies` 10 tests in 100.6 s.
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded" (180.3 s of CPU).
- The app's test crate: 873 passed, 2 ignored, plus 2 and 5 in the other binaries (880 in all, as the author says), 162 s.
- The worktree ends clean at 5c6da230. My probes were built only in `b2/src`; every app I started was quit and seen gone.

## Probes not run
- A grid whose second row is the first shifted by one: the document refuses two directions along one axis.
- A counterbore whose seat is deeper than its Blind drill (the one place where the box could miss part of a cut). By reading, it cannot change a count: two cuts of one row's shape can only lie one inside the other when they coincide, and then their boxes meet.
- `same_cut`'s premise for a Hole at the points of a sketch whose points drill from different faces (each from its own surface, N-083).
- A designer's own part this round. The saved parts (53 files) are the regression set.

Clock: start 20:38:15 PST, end 21:05:23 PST (read with `date`).

## One more side step: a big hole a hair off (`zzm_h3_big_sliver`)
A hole d 100 Through a block 300 x 200 x 300, Linear 2 by 1e-6 and by 2e-6. By hand the copy would shave 0.02 and 0.04 mm3.
- At 1e-6, `same_cut` holds and the row fails with "removes nothing more" (no tolerance in the words).
- At 2e-6 it is measured, and the measure (two exact builds, with `same_volume` at most 0.0005 mm3) finds nothing more. The row fails "... removes nothing more (under 0.0005 mm3, measured with the drill that cuts)".
- So the kernel itself treats faces 2e-6 apart as one, and it would build no sliver either. The words are true of what the kernel builds, not of the ideal figure.
- This is the kernel's tolerance, not this branch's rule, and no designer patterns at a micron. Listed, not held.
