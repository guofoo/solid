**N-571 passed.** All four changes are committed on `shellwalls1` at `1d1879a0`. No right body regressed on any route. No right final reading lost accuracy, changed state or got a coarser step. Tracked and demo fixture readings stayed fixed.

Start Sat Dec 19 17:11:42 PST 2026. End Sat Dec 19 19:24:01 PST 2026.

## Measurements

I re-scored `round1_base.tsv`, `round1_a2.tsv` and `round1_both.tsv` with `gate8.py` and `score8.py`. Each has 23,392 comparable class rows, 465 older readings and 327 readings from 109 tracked Shells. The class entries below give raw bodies within 10⁻⁶ / readings also within one step for both volume and area / refused. See `counts8.tsv`.

| Route | Merged base | A2 | A2 with V5 |
|---|---:|---:|---:|
| new | 4771 / 4730 / 1891 | 5561 / 5526 / 1195 | 5561 / 5526 / 1199 |
| for_command | 4289 / 4268 / 1891 | 5328 / 5328 / 1195 | 5328 / 5328 / 1199 |
| mesh_only | 3277 / 3271 / 3107 | 4552 / 4552 / 1972 | 4552 / 4552 / 1976 |

Volume steps over one tenth / over half of hand volume were as follows.

| Route | Base | A2 | A2 with V5 |
|---|---:|---:|---:|
| new | 291 / 117 | 410 / 136 | 406 / 132 |
| for_command | 1237 / 462 | 1468 / 514 | 1464 / 510 |
| mesh_only | 1237 / 462 | 1468 / 514 | 1464 / 510 |

The nine permitted last-digit shifts were 2578, 2579, 2582, 2600, 2806, 2807, 2916, 3644 and 3650. Five moved closer and four straddled midpoints. All 104 command changes retained their final answers. V5 refused four additional lip cases per route, 2170, 2171, 2178 and 2179.

All 195 previously lost and 144 tilted readings came within both steps. Of 465 older rows, 405 also passed the raw test, 27 were refused and 33 missed 10⁻⁶ at billion-mm scale, worst 4.54 × 10⁻⁶. The large-block regression checks both wall planes and allows 5 × 10⁻⁶ on raw volumes above 10¹⁷ mm³. The gate counts retain 10⁻⁶.

| Changelog example | Merged base mm³ | Now mm³ | Hand mm³ |
|---|---:|---:|---:|
| Lost walls, height 120000001 | 430000000000000 | 1900000000000000 | 1872000014735999.99 |
| Solid block 1390 | 192000 | 17000 | 17025.141 |
| Tilted 1 km slab | 51580000000 | 51500000000 | 51499992450 |

## Commits and take-outs

The earlier merges took main to `194525a6` and the aboutdigits1 trial to `3882c332`. I merged `30dac0bd` at `f9a3a945` to bring in the changelog entries. Only documentation and the changelog differed from the measured merge.

- `fd39d2a2` builds flat Shells directly in engine `shell.rs` and `shell/direct/{mod,convex,cells}.rs`. It intersects up to 32 convex supports or classifies right-angled cells and checks that openings survive.
- `9a7360ef` adds V5 in `mesh_engine.rs`, `shell.rs`, `shell/direct/{mod,cells}.rs` and `shell/verify.rs`. It compares a fallback with an independent inset where available and samples walls and cavity where applicable. Closure and positive material are required. Compensated sums about a common origin must show removal above 10⁻¹⁰ of stock so rounding alone cannot establish a cavity.
- `97c7ba03` adds engine `shell/seams.rs` coverage, `tests/shell_flat/{main,hand,stocks}.rs` and model `tests/shell_walls.rs`. The tables cover 4,368 flat recipes, 1,568 plane controls, large prisms, saved documents and lip refusals.
- `1d1879a0` updates `CHANGELOG.md` with the three readings and the remaining curved-wall, lip, exact bevel and exact mass cases.

I ran the tests at the two successive removal points before restoring each patch. Without A2, engine and model exited 101 with two and three failures. Without V5 and the volume check, three tests failed, exit 101. Selected panic lines follow.

```text
cell 1390 raw volume 191881.33333333337 expected 17025.141029780265
size=[100000000.0, 120000001.0, 60000000.0] t=0.06 mask=13 volume 430000000000000, expected 1872000014736000 step 10000000000000
size=[1000000.0, 1000000.0, 10000.0] t=0.05 mask=18 volume 51580000000, expected 51499992450.00025 step 10000000
cell 2170 returned a body
assertion failed: check_volume(&stock, &copy).is_err()
```

Without V5, 6630 gave the old closure message. Restored, it and the flat lip cases give “The shell did not leave the requested walls and cavity. Try another thickness.” I corrected a new test that assumed every coarse figure was readable. Properties suppresses a positive figure rounded to zero. The restored tests passed.

All four previously oversized recipes built within step in both trials. In `round1_four.tsv`, written volume / area were 8700 / 35000 for 1016, 3500000 / 3510000 for 2298 and 2870000 / 2880000 for 2299. Cell 1592 gave exact 878200.362 / 3514001.17 on final and 880000 / 3510000 on both previews.

## Final runs

Release, offline, four build and test threads, one foreground run at a time. Seconds are from `date`. Logs and `runs8.tsv` are in the report folder.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 495 | 0 | 0 | 684 |
| Model with --no-fail-fast | 0 | 922 | 0 | 4 | 6581 |
| Seven guards | 0 | 44 | 0 | 0 | 165 |
| Volume gate, bodies | 0 | 39 | 0 | 0 | 81 |

All 39 bodies matched, none skipped. The gate reported 231.7 CPU seconds. The four ignored model tests are measurements.

I used the saved trial sweeps and single-threaded scoring. I did not repeat the full sweeps or peak-memory probe. A2 carried forward 7,947 curved readings from base and the combined trial carried forward 7,944, rerunning 6630. Eleven prior baseline gaps remain outside the comparison. No window, demo script, process listing or vendor suite ran.

## `git log --oneline 12fbeb1d..HEAD --first-parent`

```text
1d1879a0 Describe flat Shell repairs, fallback refusals and remaining errors
97c7ba03 Check Shell bodies and readings against closed forms and saved documents
9a7360ef Verify fallback Shell walls and require measurable removal from stock
fd39d2a2 Build flat Shells directly from inset planes or rectilinear cells
f9a3a945 Merge commit '30dac0bd' into shellwalls1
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
