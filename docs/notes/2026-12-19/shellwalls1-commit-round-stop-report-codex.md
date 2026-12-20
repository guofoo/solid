**STOP N-559. Both trials moved the same 104 right `for_command` rows into stage 1’s ≥0.5% volume band.** No repair commits. The complete cells are in `stop6_a2.tsv` and `stop6_both.tsv`. All 104 changed from exact to triangles. The largest miss was cell 1119, where the command wrote 100,000 mm³ at a step of 100,000 for 50,527.158 mm³, a 97.91% miss.

Start Sat Dec 19 15:50:01 PST 2026. End Sat Dec 19 17:02:16 PST 2026.

## What changed

All 104 bodies agree with hand before rounding. The largest relative error across volume and area was 4.08 × 10⁻¹³ or less. Both written figures stayed within one step. The stage 1 scorer tests percentage before step agreement, so it labels these rows “hollow in part”. The evidence points to lost precision in the command reading. I recommend keeping the stop and separating geometric error from written precision in the next ruling.

The 104 comprise 37 three-edge, 25 adjacent, 21 four-edge, 12 prior top, 8 opposite and 1 single-edge cases. In cell 468, an 8 × 6 × 4 block with two adjacent chamfers of 0.6, wall 0.5 and one opening, the exact command wrote 74.874 mm³ and 311.341 mm² at steps of 0.001. A2 measured 74.873918 and 311.340850 but wrote 70 and 300 at steps of 10 and 100.

On the merged base the triangle path failed on all 104, with 80 closure errors, 22 cavity errors and 2 hollowing errors. The command retried exact. A2’s successful preview ends that retry at `mesh_engine.rs:521–542`. Chamfers carry finish uncertainty from `finish.rs:394–398` through `mesh_engine.rs:798–803`. The removed volume and replaced face areas enter the estimate at `finish_spread.rs:48–74`.

## Merges and measurements

`git merge main` fast-forwarded `12fbeb1d` to `194525a6`. Merging `trial/aboutdigits1-main3` at `18ea0829` gave `3882c332` cleanly on `shellwalls1`.

Each of `round1_base.tsv`, `round1_a2.tsv` and `round1_both.tsv` has 24,184 rows. The class has 23,392 comparable readings, excluding 11 prior gaps. Counts below are right / off under 0.5% / hollow in part / solid / refused. The three `counts6_*.tsv` files give transitions.

| Route | Stage 1 | Merged base | A2 | A2 with V5 |
|---|---|---|---|---|
| new | 4735/887/684/20/1472 | 4607/810/472/18/1891 | 5100/804/699/0/1195 | 5100/804/695/0/1199 |
| for_command | 4171/260/1832/62/1472 | 3961/224/1664/57/1891 | 4545/0/2057/0/1195 | 4545/0/2053/0/1199 |
| mesh_only | 3325/175/1831/62/2404 | 2964/6/1663/57/3107 | 3769/0/2056/0/1972 | 3769/0/2052/0/1976 |

The merge alone changed 1,825 class states and 6,029 written volume or area pairs among bodies built both times. Neither trial refused a measured right row, moved one beyond a step or changed a right final state. Cell 1390 went from 192,000 to 17,000, raw 17,025.141. Cell 1139 went from 190 to 60, raw 55.628. V5 refused lip cells 2170, 2171, 2178 and 2179 on all routes. Rounded lip 6630 already failed closure on the base. With V5 all three routes said “The shell did not leave the requested walls and cavity. Try another thickness.”

Of the old 465, stage 1 had 195 lost, 144 tilted, 33 right, 21 other and 72 refused. The base had 186 lost, 144 tilted, 36 right and 99 refused. Both trials gave 438 within step and 27 refused, including all 195 lost and 144 tilted within step. I compared volume and area without recounting plane partners.

Across 109 tracked Shells on three routes the merge changed 105 written pairs. Neither trial changed volume, area, size, centre or state against the base, including the history plate demo fixture.

## Trials and runs

I reversed both trial patches. `a26.diff` covers engine `shell.rs` and `shell/direct/{mod,cells,convex}.rs`. `v56.diff` covers `shell.rs`, `mesh_engine.rs`, `shell/direct/{mod,cells}.rs` and `shell/verify.rs`. The trial `check_volume` required closure, positive material and removal above 10⁻¹⁰ of stock, using compensated sums from the same origin. This keeps a few rounding units of apparent removal from counting as a cavity.

All four previously oversized recipes built on both trials. Written volume / area in mm³ / mm² from `round1_four.tsv` agreed within step.

| Cell | new | for_command and mesh_only |
|---|---|---|
| 1016 | 8700 / 35000 | 8700 / 35000 |
| 1592 | exact 878200.362 / 3514001.17 | 880000 / 3510000 |
| 2298 | 3500000 / 3510000 | 3500000 / 3510000 |
| 2299 | 2870000 / 2880000 | 2870000 / 2880000 |

Release offline probe builds and sweeps exited 0. Build / sweep seconds were 30.08 / 3962 base, 50.55 / 58 A2 and 40.42 / 66 combined. These were measurements with no test pass, fail or ignore counts. Both trials reran all 15,445 comparable flat rows, the old sample and tracked parts. The `measurement` column identifies 7,947 curved readings carried from base for A2 and 7,944 for combined, which reran 6630.

The stop preceded test and changelog commits, take-outs, full engine and model tests, seven guards and the volume gate. No independent full curved rerun, repeat of the 11 missing base readings, peak-memory measurement, window, demo script or process listing.

## `git log --oneline 12fbeb1d..HEAD --first-parent`

```text
3882c332 Merge branch 'trial/aboutdigits1-main3' into shellwalls1
194525a6 Decision N-559 (shellsolid1 stage 1 in: the solid Shells traced to the erosion's Boolean and a check that passes its own stock; the flat Shell built directly (A2) with the check V5 behind it, on shellwalls1 on top of aboutdigits1's trial; shellmass1 and shellcurve1 queued), the engineer's report with its tables and diffs, and the message
ca43d553 Decision N-558 (sweepdoubt1's commit round in: the placing committed, both crates and the gate green; its trial gated and on a node; the read briefed; the guards owed, my message's gap again; the engineer measures sweepfaces1 next), the engineer's report, the message and the brief
006a4486 Decision N-557 (timeoutmask1 round 4 stopped on its rule: a count of polls is a clock too; the seam moved to an expiry made at the check after the attempt, no change under vendor), the stop report with its counts and the message
60f65f1a Decisions N-555 (review CK of repeattoggle1 clean: it merges when its node run is green; review CM started) and N-556 (chainend1 stage 1 in: the kink split is the form, its thresholds wait for a table of every curve maker's turns; stage 2 briefed), the reviewer's report, the engineer's report with its tables and diffs, and the message
aa779c81 Decisions N-553 (timeoutmask1's whole run red on the Mac mini on a test that depends on the machine; round 4: lateness placed by count) and N-554 (mirrorframe1's guards green; the copy rows measured, the branch never worse than main; the marked lookup built on mirrorfuse1), the node's note, the engineer's report with its tables, and the two messages
2b384367 Decision N-552 (shelldrop1 stage 1 in: the dropped bevel's cause is the kernel's region selection, repair iv ruled and queued; a worse fault found, Shells that stay solid, shellsolid1, measured first; neither plane check taken), the engineer's report with its tables and diffs, and the message
3248f748 Decision N-551 (mirrorframe1 round 3 in and whole on its tables; its trial gated and on a node; the second read briefed; the guards owed, my message's gap; the engineer measures mirrorfuse1 and circslot1 next), the engineer's report with its tables, the message and the brief
ced83b46 The node's whole run of repeattoggle1's first trial (8ad485e5, the head before round 3): green, 2,907 passed, 34 demos; a baseline
ff425ea1 Decision N-550 (chamferabout1 stage 2 in: Law A1 committed, A2 measured and left out; it waits for aboutdigits1's merge; chainend1's measurement briefed for the same agy engineer), the engineer's report with its tables and the brief
c8f7b302 Decision N-549 (loftmatch1 round 4 in, item 1 stopped on its rule: the cutter's repair waits for chainend1, the branch prices the wedge in the doubt, law J (f); round 5 briefed; review CH's second read started), the engineer's report with its tables and the message
d7751291 The node's run of the facade's crate on timeoutmask1's trial (d948b046): green, 48 passed, 10 ignored; the whole run with the kernel's tests is granted
a44f20ab Decision N-548 (review CJ of dimvalue1 clean; shellwalls1 stage 1 complete, the walls' check taken in principle and one table short; shelldrop1 found on the history plate and its measurement briefed; slabtilt1 queued; review CK started), the reviewer's report, the engineer's final report with its tables and the message
339de21e Decision N-547 (chamfersize1's owed tests in; the architect's read of facade commit a12bfc85, inspection and measurement on clones: taken; its trial gated and its two runs queued on the Mac mini; review CM briefed; shallowarc1 stage 2 started), the engineer's report with its rows and the brief
06bb9c83 Decision N-546 (entryomit1 round 3 in and whole; its trial with today's main built by hand, the changelog conflict resolved and gated, on a node; review CH's second read written; review CL of copysay1 started as the first agy review), the engineer's final report with its evidence, the message and the node's green run of fieldundo1's trial
f9182407 Decision N-545 (copysay1's cut in and whole: 279 saves main's byte for byte, 21 Hole notices the only difference; its trial with today's main gated and on a node; review CL briefed for a fresh reviewer with windows), the engineer's report with its table and the brief
c4a55ca1 The node's whole run of entryomit1's first trial (fdf81b91, the head before round 3): green, 2,904 passed, 34 demos; a baseline
ec13dcfe Decision N-544 (repeattoggle1 round 3 in and whole; its trial with today's main gated, exact.rs a reproduced three-way merge, and on a node; review CK briefed for a fresh reviewer; chamferabout1 stage 2 started), the engineer's report with its table and the brief
60830255 Decision N-543 (shellwalls1's measurement stopped a second time: exactdoubt1 measured and ruled in principle, the kernel to report what it summed; a triangle-built size that aboutdigits1 already repairs; a measurement no longer stops on what it finds), the engineer's second report with its tables and the message
500f7abe Decision N-542 (review CI of mirrorframe1: not clean on a damaged mark that moves a row; the frames must reach every kind of body; one round, tables first; mirrorfuse1 and circslot1 queued), the reviewer's report and the round's message
2ee4e0b1 Decision N-541 (shellwalls1's measurement stopped at a wrong exact figure on a 100 m Shell: a second fault, exactdoubt1, measured in the same stage; the cause of the lost walls accepted; the stop rule narrowed), the engineer's stop report with its replay table and the message
68e7360d Decision N-540 (sweepdoubt1: the placing is ii-a, stations on the arc except the leg at each end; law G's one exception; sweepfaces1 queued), the engineer's second report with its tables and the message
```

`git status --short` was empty.
