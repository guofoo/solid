# Review BB of `chamferend1` (Opus 5.5), 2026-12-14 04:10 to 04:46, on the trial merge `d849eebf`

Saved by the architect from the reviewer's hand-back message, unchanged. The reviewer could
not write a report file (the harness refused), so the message is the report. Its evidence
is in the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBB/`.

Two errors of the brief that the reviewer met, both mine: the export forms take the output
first (`--export-step out in`), and the facade's test runs as
`-p makepad-csg-brep-model --test corners`, not by `--manifest-path`.

---

Clean by N-101: no lost work and no wrong part or number found on `trial/chamferend1` at `d849eebf`.

Review BB of `chamferend1`, 2026-12-14, 04:10 to 04:46 by `date`. I wrote no `report.md`: the harness refused report files from a subagent, so this message is the report. The worktree /Users/edwardtan/git/solid-new/.worktrees/audit is clean, on `trial/chamferend1` at `d849eebf`, with the repair in. I committed nothing. Evidence is in /private/tmp/claude-501/s/283008210176/scratchpad/reviewBB/.

**Replay and put-back**
- **The part:** a 100 x 40 x 20 block cut by a Loft (r6 at z=-5 to r4.5 at z=25), with Chamfer 1 mm on the 45.25 mm piece of the top front edge that ends at the wall.
  - I made it with a temporary probe test, `zz_reviewbb_probe.rs` (copy in the evidence folder). It was in the worktree only while nothing else ran and I removed it straight after; `git status` was empty afterwards.
- **Repair in** (hidden window, release build of `d849eebf`):
  - The window reads "volume 79108.86 mm3", with no "about" and nothing said.
  - The worker's answer is exact, 9 faces, and removes 22.625482. By hand it is 22.625459 (0.5 x 45.25 = 22.625, plus 0.000459 for the leaning curved wall).
  - In the frames (w1/bottom-zoom.png, w1/orbit.png) the bevel reaches the wall and follows it.
- **Repair out** (three lines removed with `git apply -R`, nothing running):
  - `chamferend` fails on content, not on a wait: 0 passed, 2 failed.
  - It prints "Chamfer removed 21.519205624 … exact=false, the exact surface failed its triangle check".
  - The DIFFERS list grows from 23 to 29. The table differs from the record in exactly the six cells: four conical Loft Chamfer 1, and torus (arc) widens Chamfer 2 at one end and at both ends. The old figures are 21.519206, 21.902167, 18.038411, 18.804335, 63.378654 and 26.757307.
  - The window reads "about 79110 mm3, approximate: the exact surface failed its triangle check", and the bevel ends square at the wall (w-out-loft-ch1/frame.png).
- **Put back:** `git checkout`, status empty, rebuilt. The window reads 79108.86 again.

**Hand figures**
- My own check uses Gauss-Legendre (not Simpson), with the walls taken from the parts' own definitions (not from `Case::offset`). It matches the record's hand figure to six places in every cell I checked:

| Cell | Hand figure |
| --- | --- |
| upright plane, Chamfer 1 | 22.5 |
| tapered Loft, Chamfer 1 | 22.616667 |
| tapered Loft, Chamfer 2 | 90.433333 |
| conical Loft, Chamfer 1, one end | 22.625459 |
| conical Loft, Chamfer 1, both ends | 20.250919 |
| conical Loft, Fillet 1 | 9.710262 (with the arc as the variable; my plain form's square-root end gave 9.710237) |
| sphere (a revolved arc), Chamfer 2 | 88.168936 |
| torus (arc), Chamfer 2, narrows | 66.666372 |
| torus (arc), Chamfer 2, widens | 66.106452 |
| torus (circle), Chamfer 1 | 16.527631 |

- **Independence:** `Case::hand` integrates `50 - offset(u, w)`, a closed form taken from the tool's defining numbers. It never reads a mesh, so it is independent of the body it is compared with. The test's assertion on the picked edge's length ties those numbers to the built body.

**The 23 cells that miss**
- All 23 are "torus (circle)", each "approximate (revolving a circle uses triangles)".
  - 24 approximate cells in all, every one of them that wall; the 24th is within tolerance (+0.000961).
  - 90 exact cells, the largest difference 0.000347.
  - No exact body has a wrong volume.
- On a window, "about 78129 mm3, approximate: revolving a circle uses triangles".

**Clock**
- `Instant` and `Duration` only set the deadline at now plus hang-seconds (900) for `recv_timeout`, which waits for the worker's final reply. No sleep, no shorter deadline, no assertion on time.

**Side steps on hidden windows** (window figure; hand figure from my script)

| Part | Window | Worker's figure | By hand |
| --- | --- | --- | --- |
| Chamfer 1 on the left piece | 79108.86, exact | removes 22.625486 | 22.625459 |
| Both pieces in one Chamfer | 79086.2, exact; the bevel reaches the wall on both sides | removes 45.250968 | 45.250919 |
| Fillet 1 | 79121.77, exact | removes 9.710249 | 9.710262 |
| Chamfer 0.1 | 79131.255, exact | removes 0.226242 | 0.226243 |
| Chamfer 5 | "about 78570 mm3, approximate: the exact finish could not be verified. Try a smaller size" | (approximate) | none: the bevel passes behind the cut |
| Top circle r3.5, saved file edited then opened | 79260.87, exact, nothing said, the bevel follows | | 79260.867511 |
| Sketch 3 moved live z=25 to 20 | 79156.35, exact, nothing said, the bevel follows | | 79156.352559 |

- **Undo and Redo** (on the window):
  - Size 2 gives 79040.9. Undo gives 79108.86, Redo 79040.9, Undo 79108.86.
  - Remove Feature gives 79131.481; Undo, Redo and Undo move between that and 79108.86.
- **Save and reopen:** the saved file is identical to the part, and it reopens at 79108.86. The window shows two decimals, so "to the digit" is only to what is shown.
- **Exports:**
  - The brief's form `--export-step in.solid out.step` is refused by the app: "A .solid document cannot be replaced by an export". It exits 1 and the input is unchanged. The app's form is `--export-step out in` (app/src/export.rs:582-594).
  - In that order STEP exits 0 with 9 faces (9 PLANE, 1 CONICAL_SURFACE).
  - STL exits 0 with 488 triangles and a volume of 79113.7384. That is +4.88 over the body, from the faceted cone; the stock's STL is +4.85 over its body. The two STLs differ by 22.5934. So the STL is the body's within its facets.

**Record on the trial merge**
- `refsay` 1 passed, `refgone` 32 passed, `chamferend` 2 passed.
- `refsay`'s table on the trial merge has 55 lines and no cell for this Chamfer. The 84-cell table that had one was `loftnames1`'s (`6ccd2894`), not on `main`. So no cell moved, and there is no old-and-new pair to report.

**Changelog**
- Each sentence matches what I saw.
  - "By revolving an arc": the cells that turned are the torus arc at 2 mm, widens below. The sphere, also a revolved arc, was already exact.
  - The Loft's +0.0006 is confirmed: 79131.481101 against 79131.480531.
- **Placement:** the piece's "Still open" list is at CHANGELOG.md line 259, 252 lines below its piece (line 7), just before `refsay1`'s piece. There it reads as the "Still open" of the piece before it. It needs moving at the merge.

**Runs** (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; real/user/sys seconds)

| Run | Result | Seconds |
| --- | --- | --- |
| Build of the app and remote client | built | 14.82 |
| Probe | 1 passed | 9.34/2.87/0.33 |
| Model: three suites | 35 passed | 637.06/616.18/2.76 |
| Facade, brief's `--manifest-path` form | did not run (workspace error inside the worktree) | |
| Facade: `-p makepad-csg-brep-model --test corners` | 2 passed | 1.50/1.87/0.23 |
| App: `-p solid -- edge_edit::` | 53 passed | 219.91/547.20/21.94 |
| Demos v0.12, v0.24, v0.34 | 3 passed, 0 did not | 149.54/138.57/9.95 |
| `tools/gate/volumes.sh` | 39 compared, all as recorded; `volumes.txt` identical to `main`'s | 143.00/301.72/2.81 |
| Repair out: build | built | 7.25 |
| Repair out: `chamferend` | 0 passed, 2 failed | 138.25/75.54/0.84 |
| Repair back: build | built | 5.06 |

- I started 15 hidden windows. Each was ended with the remote client's `quit` (exit 0) and confirmed gone by pgrep.
  - One of my waiting scripts missed "about" and spun after I had quit its window; I stopped that background task of mine.
- Nothing of mine is running.

**Of main** (not the branch's; neither decides the first line, and I checked neither on a build of `main`)
- The left and right pieces of Line 1 are both described "Extrude 1 edge (Line 1 / end)". Their stored ends differ, so the pick is right and only the words are alike.
- For the revolved-circle part, the window's "about" figures (about 78145 and about 78129) differ from the display worker's figures in the test (78149.558 and 78133.025) by about 4 mm3. Both are said as approximate.

**Not run**
- The facade change itself (yours), the facade's whole suite and the kernel suite.
- The model, engine and app whole crates, and the other 31 demos.
- The side-step parts on `main` or with the repair out.
- A circle radius edited in Edit Sketch on a window (I edited it in the file; the live edit moved Sketch 3's Z).
- Reopening after a save at a different size.
- STEP re-import.
- A visible GPU window: all frames are from hidden windows.
