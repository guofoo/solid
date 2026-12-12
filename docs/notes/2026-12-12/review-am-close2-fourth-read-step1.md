# Review AM of `close2`, fourth read, step 1 (Opus 5.5), 2026-12-12, 07:52 to 08:06: `e6ac7fb8` makes false trades that `b7aad797` does not

The reviewer's hand-back, word for word, read at 08:07. Step 1 was one targeted probe the
architect asked for after reading `e6ac7fb8` (decision N-212): is a freedom carried by
several points together still seen? Its figures are `review-am-close2-r4-step1-figures.txt`
beside this file; its probes are `probe/ram_probe4.rs`, `ram_probe4b.rs`, `ram_probe4c.rs`
and the two instruments in the reviewer's folder. The ruling is decision N-213.

---

AM, fourth read, step 1 (07:52–08:06). **e6ac7fb8 makes false trades that b7aad797 does not make.** At about m ≥ 8 a freedom carried by a body of points goes unseen.

**Direct cases** (I asked `length_follows` directly on hand-built trial sketches): free neighbour and rim contact, m in {1,2,3,4,5,8,13,21,34}, with and without 3 free lines, start tied and free. 216 cases per head.
- **b7aad797:** refuses all 216. My own drag of 0.5 mm changes the side in all of them, so every refusal is right.
- **e6ac7fb8:** trades 33, and all 33 are false.

| Case | Traded on e6ac7fb8 | Body's largest move in a pose | Side change |
|---|---|---|---|
| Neighbour, slide or turn | m = 8–34 | 1.5e-3 at m=8 down to 7.6e-5 at m=34 | 5e-7 down to 3e-11 |
| Rim, slide | m = 5–34 | — | — |
| Rim, turn | none | — | — |
| Free start, neighbour turn | m = 5 and 13–34 | — | — |
| First-order controls | none, all 72 refused | — | — |

The drag truth on every false trade: 6.4e-2 mm (neighbour), 4.2e-3 mm (rim). My instrument agrees with `length_follows` in all 216.

**Through the Line tool** (Return and click, start at the origin, extra 0 and 3): a 2 mm typed link with Alt, then 3 mm steps, then a long side back to the start's vertical.
- e6ac7fb8, m=13: "The length of Line 13, 17 mm, follows from the close and was not added". A drag of 0.5 mm changes it by 6.35e-2 mm.
- e6ac7fb8, m=21: the same receipt for 29 mm.
- b7aad797 on the same cases: "…was not squared", which is right.
- m = 3, 5, 9, 35 and the start away from the origin: not traded on either head.

The worktree is now at e6ac7fb8 and clean. No app was started. Figures are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAM/r4-figures.txt.
