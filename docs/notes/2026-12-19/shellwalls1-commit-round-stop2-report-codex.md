**STOP N-570, gate 2. Nine right final volumes change by one written step with A2, and the same nine with A2 and V5.** All nine are triangle answers before and after. State, area and both steps stay fixed. Both volumes are within one step of hand in every pair. These cells are separate from the 104 command readings, whose final answers stay unchanged. No repair commits.

Start Sat Dec 19 17:07:25 PST 2026. End Sat Dec 19 17:09:15 PST 2026.

## Final readings that stop the round

`stop7.tsv` contains the inputs, hand figures, raw and written figures and steps for all three builds. Volumes are in mm³.

| Cell | Stock | Base | Either trial | Hand |
|---|---|---:|---:|---:|
| 2578 | Cut | 798892.49 | 798892.50 | 798892.5 |
| 2579 | Cut | 559591.99 | 559592.00 | 559592 |
| 2582 | Cut | 798885.37 | 798885.38 | 798885.375 |
| 2600 | Cut | 798800.37 | 798800.38 | 798800.375 |
| 2806 | Six sides | 69.198 | 69.197 | 69.1975 |
| 2807 | Six sides | 51.698 | 51.697 | 51.6975 |
| 2916 | Six sides | 798875.49 | 798875.50 | 798875.5 |
| 3644 | Draft | 3173692.79 | 3173692.80 | 3173692.795356 |
| 3650 | Draft | 3172122.89 | 3172122.90 | 3172122.895558 |

Five move closer to hand. Four straddle a rounding midpoint. For example, 2806 goes from 69.1975000000002 to 69.19749999999998. I recommend allowing a one-step change when the state and steps stay fixed and the written error does not increase, with midpoint ties counted equally.

Six more final bodies met the relative tolerance on base but already missed a written step. Both trials bring 2584, 2585, 3256, 3590, 3592 and 3595 within step. See `corrected7.tsv`. Separately, old sample `edge-120000000-0.05999999-61` corrects its Y span from 120000000.12 to 120000000 mm.

## Other gates and coarse steps

I re-scored `round1_base.tsv`, `round1_a2.tsv` and `round1_both.tsv` with single-threaded `gate7.py`. Each has 23,392 comparable class rows, 465 old readings and 327 tracked readings. No right body regressed or was refused at 10⁻⁶ relative tolerance on both raw figures. No changed volume or area pair ended outside a step. No tracked or history plate fixture figure changed. The previous trials carried forward 7,947 curved readings for A2 and 7,944 for combined.

Each entry below gives right bodies / steps over a tenth of hand volume / steps over half. See `counts7.tsv`.

| Class route | Merged base | A2 | A2 with V5 |
|---|---:|---:|---:|
| new | 4771 / 291 / 117 | 5561 / 410 / 136 | 5561 / 406 / 132 |
| for_command | 4289 / 1237 / 462 | 5328 / 1468 / 514 | 5328 / 1464 / 510 |
| mesh_only | 3277 / 1237 / 462 | 4552 / 1468 / 514 | 4552 / 1464 / 510 |

## Changelog examples and runs

| Example | Merged base, mm³ | Either trial, mm³ |
|---|---:|---:|
| shellwalls1, height 120000001 | 430000000000000 | 1900000000000000 |
| shellsolid1, 1390 | 192000 | 17000 |
| slabtilt1, 1 km slab | 51580000000 | 51500000000 |

The earlier merges fast-forwarded to `194525a6` then merged `18ea0829` at `3882c332`. The three still-open entries are on later main in `30dac0bd`. The branch remains at the measured merge. The patches remain in `a26.diff` and `v56.diff` only.

The earlier `round1_four.tsv` has all four recipes built within step on both trials. Written volume / area were 8700 / 35000 for 1016, 3500000 / 3510000 for 2298 and 2870000 / 2880000 for 2299. For 1592 the exact final gave 878200.362 / 3514001.17 and both triangle routes gave 880000 / 3510000.

The rescore exited 0. The stop preceded source, tests and changelog commits. No new engine probe, take-outs, engine or model suite, seven guards or volume gate ran. There are no new test counts or timings. No window, demo script or process listing.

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
