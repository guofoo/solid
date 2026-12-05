# kernel2, the facade's commit: the engineer's second hand-back, and the architect's reading

Branch `kernel2`, head `93abbb51` (`0c59359c`: `vendor/csg_brep_model` only, `src/ops.rs`,
`src/query.rs`, `tests/face_width.rs`; `93abbb51`: one line of the changelog). From the
review in `kernel2-handback.md`, 10:58 to 11:42. Evidence kept in `kernel2-work/`
(`sweep.txt`, `annulus-old.txt`, `face-width-repair-out.txt`, `drive-out.txt`, the
sweep's test as `zz_sweep.rs.txt`).

## The engineer's message, as it came

> Can this be merged: Yes. Branch kernel2 (worktree /Users/edwardtan/git/solid-new/.worktrees/v016) is clean at head 93abbb51. The same report also went to main by SendMessage.
>
> **Commits**
> - 0c59359c changes only vendor/csg_brep_model: src/ops.rs, src/query.rs and the new tests/face_width.rs. Nothing under vendor/csg_brep was touched.
> - 93abbb51 adds one changelog line.
>
> **The finding was real.** A round boss on a flat annulus, touching a plate's straight side so the kernel cannot close the corner at (0,0,4), radii 15|18 and 100|103.
> - Old code: R3 and R4 were both told "does not fit: ... 2.999 mm wide" (2.993 at radius 100), so a 3 mm fillet beside a 3 mm face was wrongly refused for width.
> - Now: R3 says "cannot close the corner at (0.000, 0.000, 4.000), where 2 of the selected edges meet"; R4 says "3 mm wide".
>
> **Which way: the exact figure.** query::least_distance starts from the nearest sample pairs on the two curves and minimises in both parameters to well within 1e-9. query::face_width_beside is the one public measure, and ops uses it. Why: the engine wants one number it can call; a sentence with no figure would still need a bound worked out for each curve.
>
> **Table (face_width.rs):** 42 cells, 7 neighbour shapes x 3 widths (size - 1e-3, size, size + 1e-3) x sizes 1 and 3. Every cell reaches the corner refusal.
> - 14 cells are told the face is narrower, each figure the hand figure to 1e-6; the measure itself matches to 1e-9.
> - With the old chord measure put back, all 42 fail, and 15 cells at or over the size are told the fillet does not fit.
>
> **Fact 1.** The reviewer's files on the hidden window, this branch, all built exact. The window writes: 17.125 -> 34153 mm3; 17.25 -> 34418; 17.375 -> 34684; 17.5 -> 34951; 18 -> 36033.
>
> **Fact 2.** Lever at 18, R3, both halves picked; the top and underneath junctions behave the same.
> - Builds: ±1e-11 in every direction; ±1e-10 along the web; every decade up to 1e-5 away from the small end (at most 2.8e-3 off the hand figure; one check finding, a cusp in a curve, at 1e-7); across the web at ±1e-5 (1.3e-3 low).
> - Refused: across the web from 1e-10 to 1e-6, and towards the small end from 1e-9 to 1e-6, with "cannot end at (1.440, ±17.942, 4.000), where the selected edge ends".
> - Some of those cells instead give the raw "upstream status 1007" (the junction comes out in three edges): one way across from 1e-9 to 1e-6, and towards the small end from 1e-8. That message has no words of its own yet.
> - At 1e-5 towards the small end, the union itself fails.
> - The sketch solver stops within 1e-6 mm, and a residual of that size is refused in three of the four directions. That points to the model owing the kernel exact coincidence.
>
> **Fact 3.** The 16.5 reading of 0.0054 low is not the kernel's tolerance. The bound is 2.0e-3 (1e-5 x the fillet faces' area), and the same kernel builds the same lever by code to 1.5e-4 low, at offsets 0 and ±8e-11. I did not find the engine's cause within ten minutes.
>
> **Runs** (once each, on the branch):
> - Facade tests: 32 passed, 0 failed, 5 ignored.
> - Engine tests: 442 passed, 0 failed.
> - tools/gate/volumes.sh: 39 bodies, all as recorded.

## The architect's reading (11:45)

- **The facade's commit is read and accepted** (N-085): `least_distance` finishes the
  sampled minimum on the two exact curves, the sentence prints the figure to the
  nanometre and is still chosen only when the face is narrower than the size by more
  than 1e-6. The architect's finding was real (2.999 and 2.993 for 3). `query` now
  holds the one public measure; `fillet2`'s engine sentence is to call it and not
  keep a second (its third round, or its merge of `main`).
- **The merge is staged and its check runs** (11:45: the kernel's own tests on a copy
  of the merged `vendor/csg_brep`, every target, the facade's, the engine's, the
  model's and the app's tests, every demo, the volumes).
- **Fact 2 is the important one, and it is not the kernel's to answer.** The sweep
  (`kernel2-work/sweep.txt`, 64 rows): with the boss 1e-10 to 1e-6 mm off the web
  end's centre the fillet is refused in three directions of four, sometimes as a raw
  "upstream status 1007"; and the union's own volume moves by 8e-4 mm3 for an offset
  of 1e-10 mm (35942.867602 to 35942.868431), which is a third decimal the window
  writes. The sketch solver stops within 0.000001 mm. So what a sketch hands the
  kernel can sit anywhere in the range the kernel takes worst, and the designer's
  lever builds because its leftover (8e-11, along the web) happens to fall well.
  Fact 3 (the lever at 16.5 reading 5.4e-3 low, not the kernel's tolerance) may be
  the same thing seen in a number. **Decision N-117** (to be recorded after the merge
  commit): what a sketch says is at one place, or of one size, it gives the kernel
  exactly; first a diagnosis, read-only (`exact1-brief.md`), because the remedy
  touches every saved sketch.
- Small and owed to whoever next touches the facade: "upstream status 1007" has no
  words.
