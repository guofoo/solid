Holds the merge: N1, a wrong part with untrue words. A Hole on a face inside the part (the floor of a channel), mirrored or turned onto the opposite face (the channel's ceiling), is judged to "land where Hole 1 has already cut, and remove nothing more"; the row fails and the ceiling hole is not drilled, though it has 37.699 mm3 to remove (the same two holes put by hand build). The test that decides it (`inside_cut`) assumes a drill's cut runs back out of the part along its axis, which is false for a drill begun inside a cavity.

# Review M, third part: the branch `hole3` (1b312e9a) before it merges

Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, detached at 1b312e9a. Start 18:46:06 PST.
Probes in /private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes: `zzm_h3_own.rs` (my parts; the documents written to `h3/docs/`), `zzm_saved_parts.rs` (every saved part; the main copy built from `git archive main` in `m/src`, its own target), `h3_mutate.py` (faults put back in a copy of the branch, `b/src`, its own target), `h3_sheave.py`, `h3_window.py`; the four earlier reviews' probes copied to `probes/prev/`. Logs in `h3/`.

## N1. CONFIRMED. Wrong part, untrue words. A copy on the far side of a cavity is taken to lie inside the seed's cut.
- Where: `crates/engine/src/hole_copies.rs`, `inside_cut` (about line 289): "the earlier cut is all of its axis line up to its end: a straight drill lies inside it when it ends no farther along that line ... (drilled the other way, back out of the earlier's cut) its beginning". Its premise, in the comment above it, is "A drill begins on a face that faces out, or in the air, and reaches back out of the part from there". A face inside a channel faces out into the channel, and back along the axis from it is the channel and then the material over it, not the outside. Called from `crates/engine/src/bindings.rs` (the loop "A copy whose cut lies inside the cut of the seed or of an earlier copy ...", about line 1166).
- Repeat (`zzm_h3_own.rs`, `zzm_h3_tunnel`; the documents `h3/docs/T1.solid`, `T3.solid`, `T4.solid`): a plate 100 x 10 x 60 (y -5..5) with a channel cut through it along X (y -1..1, z -10..10): 56000 mm3. A Hole d 4, Blind 3, on the channel's floor (point (0, -1, 0), facing up), alone: 55962.3009 (as by hand).
  - T1, Mirror across the Top plane (y = 0): the copy is on the channel's ceiling, drilled up from y 1 to 4. The row fails: "makes nothing: its copy, Hole copy 2, lands where Hole 1 has already cut, and removes nothing more". On the hidden window: "Mirror 1 (failed)", the same words, 55962.301.
  - T4, a Circular Pattern of 2 about Z: the same copy, the same failure and words.
  - T3, the control: the floor Hole and a Hole on the ceiling (facing down) put by hand: 55924.6018 = 56000 - 2 x pi 2^2 3, on the window too. The copy had 37.699 mm3 to remove and is not drilled; Hole 1 never cut there.
- The tables (1,4xx cells with the new ones) pass on the branch with this, so no table holds it.

## The designer's sheave, on the hidden window (`h3_sheave.py`)
`sheave-built.solid`; Hole 3 selected; Circular Pattern pressed; Count 4 (the default): the row "Circular Pattern 1 (3 of 4 cut)"; the panel, word for word: "3 of 4 copies cut. The copy turned 270° lands in Hole 2, an opening already there, and removes nothing (under 0.0005 mm3, measured with the drill that cuts)"; 53772.33 mm3.
- My hand: Hole 3 is at 180° and Hole 2 at 90°, both M4 tapped 3.3, Up to Next, 7 from the end. Turned 90° and 180°, the copies land at 270° and 0°, where nothing is, and cut; turned 270° it lands at 450° = 90°, on Hole 2's axis, with Hole 2's size and depth: nothing to remove. The rows read 54004.147 (Hole 2) and 53926.870 (Hole 3), so one set-screw drill here is 77.277 (the kernel to more digits: 77.272); 53926.870 - 2 x 77.272 = 53772.326, written 53772.33.
- Every word is true: "3 of 4" counts the seed as one of the four (the changelog says so); "turned 270°" is the copy that lands on Hole 2; "an opening already there" is Hole 2; "removes nothing" holds to the bound it names. The window shows four tapped holes, one of them Hole 2's.

## The four reviews' cases on this commit (their probes, copied unchanged, `h3/prev-*.log`)
- First (pocket, smaller hole, on the hub): over a 6-wide pocket Blind 50581.136, Through All with two copies "lands where Hole 2 / Hole copy 2 has already cut" (Circular 4 across the core: true), over a hole 2 wide Up to Next one left out "would cut, but ... Choose Blind or Up to Face"; the sheave 53772.329969 against 53772.329764 by the kernel's own drill. Same as the third round.
- Second (a flat-face Hole over a step): steps 0.5, 1, 2, 4 lower, Blind 6 and Through All: each to 1e-8 of its hand figure.
- Third (a plate turned by a hair): 0, 1e-5, 1e-3, 0.01° about Z: 17773.805329 each, nothing left out.
- Fourth (review K): the grid whose copies coincide is now said (my D2 below, and the window "2 of 4 copies cut ... lands where Hole 1 has already cut ..."); the counterbore across a slot: 76546.4729 = hand, the straddling copy left out "would have a seat that is not whole": true. All of review K's eight cases give its hand figures (its P6 line prints a hand 40000 low: the probe's own typo; the numeric integral it gives in its report is 76901.9723 against 76901.9797 built, as before).

## The counterbore "known limit" (`zzm_h3_own.rs`, cases A and H)
- A plain counterbored M6 (drill 6.6, seat 11 x 6.8) on a plate's top, Linear Pattern of 4, every copy on the face: all four built, 56977.1847 = 60000 - 4 x (pi 3.3^2 10 + pi (5.5^2 - 3.3^2) 6.8) exactly; Blind 8 likewise 57250.8802. Plain counterbored patterns build.
- The case the author means: a copy whose axis is over an opening narrower than its seat, here a pilot hole d 3 (or d 6) through at that copy's place. The copy is left out: "Copy 3 has its whole seat on the face at the seed's level, but its axis is over an opening, where a counterbore or countersink is not drilled: it is left out (a known limit)"; the row "(3 of 4 cut)"; 57450.145 with the d 6 pilot (57662.2027 with d 3), exactly one counterbored hole less the pilot. A simple Hole patterned the same way over the d 3 pilot builds all four (58631.5222 = hand).
- So: the row drills a hole fewer than the ruling's first line asks for (the copy has something to remove), and it says so in true words. By the definition I was given (a pattern that drills fewer holes than it says) it is not a wrong part; it is the ruling not met, said. A pilot hole that a counterbore is later drilled over is an ordinary sequence; the architect should say whether "a known limit" is acceptable for it.

## Coinciding copies by where each cut begins and ends (`zzm_h3_own.rs`, cases B, C, D)
- B: a copy Blind 4 on the axis of an earlier Hole Blind 8 (the earlier one not in the row): the row fails "makes nothing: its copy, Hole copy 2, lands in Hole 1, an opening already there, and removes nothing (under 0.0005 mm3 ...)": true, and by the rule (its only copy does not cut). A copy Blind 8 on an earlier Blind 4: built, 59798.9381 = hand (4 more removed): true.
- C: a copy d 4 Through on a larger d 6 hole: fails "lands in Hole 1, an opening already there": true. On a smaller d 2 hole: built, 59748.6726 = hand (the annulus): true.
- D: Linear 3 along the drill's own axis: fails "none of its 2 copies cuts: the first, Hole copy 2, lands where Hole 1 has already cut": true by the rule (a copy under the seed's own face drills from it). D2, a grid 2 x 2 with the second direction along the axis: 59849.2036 = two holes; on the window "Linear Pattern 1 (2 of 4 cut)", each coinciding copy named: true.
- "A copy that lies inside two earlier copies together still counts as cut": I could not build it. With copies of one size, a disc is never covered by two other discs of that size; on one axis, a Blind 6 from the top and its mirror from the bottom (D3a, 59874.3363 = hand) turned 180° about X (D3b) gives copies that each coincide with one earlier entry (said, the row fails by the rule). Not run as asked.
- N1 is where "begins and ends along its axis" goes wrong.

## My own parts (`zzm_h3_own.rs`; volumes against my hand figures)
- E, a flange: a disc r 50 x 10, a slot across it 12 wide 4 deep, eight bolt holes d 8 Through All on a circle of 35, two over the slot: 70132.2466 = 78539.816 - 4 x (the slot's area in the disc, by Simpson) - 6 x pi 16 x 10 - 2 x pi 16 x 6. Nothing left out; the window's row reads "Circular Pattern 1" with no count, eight holes in the picture. True.
- F, a 5 x 3 grid of d 5 Through All with the fifth column off the plate and one copy over a 12 x 12 x 3 pocket: 57270.7104 = 60000 - 432 - 11 x pi 6.25 x 10 - pi 6.25 x 7. The window: "Linear Pattern 1 (12 of 15 cut)" and the three copies of column 5 named "lands off the part". True.
- G, a tapped M6 (drill 5, Blind 8) on the plate's middle mirrored across the Right plane onto itself: "Mirror 1 (failed)", "makes nothing: its copy, Hole copy 2, lands where Hole 1 has already cut, and removes nothing more": true, and by the rule (the Mirror's only copy cuts nothing); the part keeps its one hole, 59842.92. The control at x 15 mirrored to -15: 59685.8407 = two holes.

## Every saved part with a pattern or a Mirror and a Hole
53 files (by-hand 4 to 8, `crates/model/tests/fixtures/`, `tools/gate/parts/`), every visible root built exact and its history: 264 lines (root volumes and row states) on `main` (built from `git archive main`, its own target) and on the branch. 261 are the same, to the third decimal; the 3 that differ are the cover's Mirror 3 in `cover-fresh.solid` and `cover-fresh-hole-timeout.solid` (two copies), failed on both: main "Hole copy 5 does not land on the part ...", the branch "makes nothing: none of its 4 copies cuts: the first, Hole copy 5, lands in the opening bounded by the side of Extrude 2 along Arc 6 and removes nothing (...)". The repair's words; the same as review K found. No saved part builds a different volume or a different number of holes.

## Faults put back (in `b/src`, a copy of the branch with its own target, so that the worktree's demos and builds never saw them; the model's hole tests: hole_copies, patterns, review_h_grid, sketch_holes, holes_from_planes; `probes/h3_mutate.py`, logs `h3/mut-*.log`)
| Fault, the change | Caught by |
| --- | --- |
| A copy in a void fails the whole row (`bindings.rs`: a measured copy that removes nothing returns an error) | 3 tests; 2 of 39 and 24 of 324 cells (183 s) |
| A copy that would cut is left out (every measured copy left out, not only those that remove nothing) | 6 tests (3 of them in `sketch_holes`); 10 of 39 and 102 of 324 cells |
| A copy with nothing to cut counted as cut (a measured copy in an opening kept) | 3 tests; 2 of 39 and 24 of 324 cells |
| Coinciding copies counted (`hole_copies::inside_cut` never true) | 5 tests (one of them `review_h_edge_grids`); 24 of 36 and 11 of 39 cells |
| The old NO_VOID words (the Up to Next copy over an opening said "drills into material and finds no void") | 1 test; 2 of 39 cells |
All five are caught. N1 is not a fault put back: it is on the branch, and every table passes with it.

## Gates on this commit
- `tools/gate/demos.sh`, every demo: 33 passed, 1 did not (838 s). v0.6 fails at "mesh-cylinder should show '565 mm3'", the window reads "about 565.5 mm3". Not this branch's doing: `main` changed that demo's expectation after the branch last merged it (8bf4add1, "a cylinder built from triangles reads about 565.5 mm3 since the facets' bound"); the branch's app reads what `main`'s does. `main` built from `git archive main` in my scratch passes v0.6, and the branch fails it twice, each time on that line. The merge brings `main`'s line in. v0.11 (changed by the branch) passes.
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded" (76 s; 255.2 s of CPU).
- `cargo test --release --offline -p solid-model`: 715 passed, 0 failed, 1,534 s of wall time (25.6 minutes, with my other jobs and the machine's other users running); `hole_copies` alone 9 tests in 112.9 s; Delete's table about 8 minutes of it.
- The worktree ends clean at 1b312e9a (`git status --short` empty); my probes were copied into it only to be built, and removed; every app started was quit and seen gone.

Clock: start 18:46:06 PST, end 19:19:18 PST (read with `date`).

## Probes not run
- "A copy inside two earlier copies together": not constructed (above).
- N1 with a pattern along X of channel-floor holes onto a raised channel's floor (a third face): only Mirror and Circular were run.
- The window was used for the sheave and seven of my parts; the review cases were run as the reviewers' model probes, not on the window.
- A counterbore over an opening on a round face; countersinks.
- A seed on a drafted or lofted face, or on a chamfer (review K listed them; still not run).
- The app's test crate on this branch (only the model's tests, the demos and the volumes were run).
- The reviews' cases were not put on the window one by one.
