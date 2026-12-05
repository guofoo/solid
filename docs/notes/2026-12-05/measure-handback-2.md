# measure: the second hand-back (the three follow-ups)

By the same Claude engineer, 01:00 to 02:18 on 2026-12-05, on what the architect sent
with the first hand-back (`measure-handback.md`). The architect's record of the
engineer's message.

**Can this be merged: Yes, for A and C. No, for B: it is not repaired.**

The branch `measure` now stands at 096ab411. My commits after 7ec093a2 are 8e31bfdd, f3cb168e, ea8f1dd1 and two merges of main (b4888c4c and 096ab411, the second bringing viewsplit).

**A (N3). The body is wrong, not the measure.** At 1e-5 the kernel merged the small case's two bores: 7 faces against 9 at 1e-3. My measure matches the closed form wherever the sliver is present. Figures are kernel / measure / closed form, in mm3:

| Spacing | 30x200x30, bores of 10 | 300x1000x300, bores of 100 |
| --- | --- | --- |
| 0.001 | 164290.036732 on all three | 82145918.366020 / .366024 / .366026 |
| 0.00003 (7 faces on the small case) | 164292.036733 / .026732 / 164291.976732 | (not run) |
| 0.00001 | 164292.037023 / .036732 (the seed's) / 164292.016732 | 82146018.502 / .384 / 82146017.366, 9 faces, sliver misplaced |
| 0.0000011 and 0.000001 | the pattern refuses ("removes nothing"), holes6's | same |

- The repair: two parallel drills of one part closer than 2e-4 add their whole possible sliver (2r x offset x the body's size) to the written bound.
- The window now writes the small case as 164292.0 (bound 0.021) and the large one as 82146020 (bound 3.0). Both hold the true figure.
- The rows are in the table. With the repair taken out, the small 1e-5 row fails.

**B. Not repaired, and no row added.**
- The body is the block's display triangles from before the exact answer. With two equal bores crossing, the facets where the bores meet (nearly tangent) have corner normals claiming an outward bulge of 833 mm3 (standoff). The facets round them show 0.8 (held). Half of the 833 is added.
- So the block with only its two bores is written 62265 +- 423 when the truth is 61842 (the triangles alone read 61854).
- The bound holds the truth, and so the facets table's present checks pass. A row would only fail under a rule that the figure must equal the truth rounded. The estimator needs its owner; it is listed in the changelog's known problems.

**C. Where the time went.** The measure CPU / build CPU, before and after the change:

| Part | Measure, before | Measure, after | Build |
| --- | --- | --- | --- |
| cap | 30.5 s | 0.2 s | 37 s, then 6.4 s |
| knob-hole | 1.4 s | 1.3 s | 21 s |
| knob2 | 0.7 s | 0.7 s | 11 s |
| cover-fresh-hole | 0.6 s | 0.5 s | 9.8 s |
| cover | 0.3 s | 0.3 s | 7 s |

- In the cap, three faces were halved to the depth limit (700k points each) chasing noise of about 1e-7 in the kernel's points. Halving now stops after four levels once it stops converging, and what is left stays in the bound.
- The volumes table: the measure took 84.6 s, now 15.3 s; the whole table took 379 s, now 286 s. On main it was 183 s, measured earlier on a quieter machine.
- I did not add the closed forms for planes with straight and circular edges.

**Volumes:** two lines moved. The cap went from .942548 to .942334 (the kernel reads .942336). pillow-h60 went from .666311 back to .666318. Neither has a hand figure.

**Changelog:** my piece is now in v0.34.1, before its known problems, and the v0.34.2 heading is gone.

**On 096ab411, after the second merge:** every target builds, engine tests pass, the app's 873+7 tests pass, and 34 of 34 demos pass. volumes.sh, written anew, and the closed-forms table were run on f3cb168e/ea8f1dd1, just before that merge, and not rerun after it; the merge brought only viewport and app changes.

## The architect's reading (at 02:18)

- **A is a sixth thing for the kernel**: two parallel bores closer than about 3e-5 mm
  are made one by the kernel's Boolean, and at 1e-5 on the large plate the sliver is
  put in the wrong place. The measure's answer (the whole possible sliver in the
  bound) keeps the written figure true at the cost of digits on a part nobody draws
  on purpose; it stays, and the case goes to `kernel1` for its table of faults.
- **The cap is the fact to look at.** The first hand-back's 85877.942548 (which I read
  as the kernel's known fault on crossed round faces) was the measure's own noise: it
  now reads .942334 and the kernel .942336. Whether the first version's bound on the
  cap was wider than that 2.1e-4 is the first question for the reviewer: if it was
  not, the bound is not a bound.
- **B is accepted as a known problem** for now: the rough figure shown while the exact
  body builds holds the truth in its bound, and is badly centred where two bores meet
  (the triangles alone are 12 off; the corrected figure 423). It is the facets'
  estimator, not the measure, and it waits for a place after the tag.
- C is accepted: 15.3 s of the table's CPU, the cap from 30.5 s to 0.2.
- Review W is given `096ab411`.
