# measure, second round: the engineer's hand-back, 05:50 on 2026-12-05

Branch `measure`, worktree `.worktrees/v019`, head `a3951c3a`. The engineer is a Claude
subagent (Opus 5.5), the same as in round 1. What it was told: `measure-round2-brief.md`
(decision N-110: this is the last round). The engineer's message, as it came:

> Can this be merged: Yes. Each quantity now shows the measure's figure only when the
> measure has checked itself and its figure lies inside the kernel's interval. Otherwise
> the window shows main's characters. That rule is asserted on every one of the 452
> rows, and they all pass.
>
> **Commits** on `measure`: 0e9d34fb (the rulings), 3427e889 (each row's route
> recorded), 17452085 (merge main), a3951c3a (volumes.txt and changelog).
>
> **Rows, with who writes them:**
>
> | Rows | Measure | Kernel, measure checked | Refused | Triangles / not built |
> | --- | --- | --- | --- | --- |
> | Mine, 120 | 17 | 93 | 0 | 6 / 4 |
> | Review W's, 209 | 42 | 136 | 3 not settled, 3 moved too far | 22 / 3 |
> | Placed at x=1e6, 120 | 14 | 67 | 5 by closure (n dA) | 30 / 4 |
> | Frusta, 3 | 0 | 3 (step floor) | 0 | 0 |
>
> **Findings:**
> - 1 to 4: repaired.
> - 5, 6, 7: the kernel's own faults. They are listed by name in KERNELS_OWN and assert
>   today's figure.
> - 8 (corner notch) and 9 (arc sweep): in known problems.
>
> **Closure alone** (fallback widened, sign rule back, convergence off). Volumes are
> Vx/Vy/Vz:
> - Ball cut at z=3: 2290/2290/3563, n dA 848. Caught.
> - Ball cut at x=3: 3563/2290/2290, n dA 848. Caught.
> - Drilled ball, pole: −88/383/91, n dA 46. Caught.
> - Axial, oblique and transverse drills: negative volume. Refused.
> - Bores ±1e-5 off axis: n dA 5.4e-4. Caught.
>
> **Rows failing with each repair taken out:**
> - Fallback widened: 15.
> - Closure off: 5.
> - Sign rule back: 6, all lost routes.
> - Origin as the frame: 7.
> - Convergence off: 0 by figures. 6 rows change route, which the route list added in
>   3427e889 now catches. That list itself was not re-run with the checks off.
>
> **volumes.txt against main:** 6 lines differ. Each now matches the review's
> independent figure, so each is nearer the hand figure.
> - knob2 (both copies): 22036.265483 → .265822
> - knob-hole-timeout: 21954.234547 → .234888
> - samples/flange: 77851.393468 → .393462
> - pb2: 248503.238908 → .238912
> - pillow-v1: 191555.397846 → .397850
>
> **CPU on the volumes table:** 313.8 s in all, 17.4 s of it the measure. A rerun on the
> committed table took 248.8 s and 13.9 s, all 39 bodies as recorded.
>
> **Tests and demos:**
> - measure_table: 5 of 5 pass.
> - Engine: 443 pass, 0 fail.
> - App: 880 pass, 0 fail.
> - Demos: 34 passed, 0 did not, run on the bare ./target/release/solid.
>
> **Text expectations:** no literal changed. The mass test's expected text is now built
> from `shown_volume` instead of `exact.volume`. New facet_table and plane_frames checks
> expect three decimals.
>
> **Formatter:** showing only a digit that both ends of the interval round to would cost
> about one digit on most rows, and would rewrite every pinned text in the app tests.
>
> **What is left** (all in known problems):
> - Where the kernel is wrong beyond its own bound, the kernel's figure is still shown:
>   sphere-plane z=-10 shows 142.418 against the true 142.41887; the bracket shows
>   96115.921.
> - 23 of 120 bodies placed a million out are built from triangles.
> - The 300×1000×300 plate shows one digit less a million out.
> - The kernel's fault 5.
> - Findings 8 and 9.

## The architect's reading (05:53)

- **The rule is the one ruled** (N-110): the measure's figure only where it has checked
  itself and lies inside the kernel's interval, `main`'s characters anywhere else, and
  "never worse than `main`" asserted on 452 rows.
- **What it buys, as handed back:** the measure writes 73 of 452 rows (17, 42 and 14);
  on 296 the kernel's figure is written though the measure checked itself. What "Kernel,
  measure checked" means (the same characters either way, or a measure that passed and
  was not used) is not said, and the reviewer is asked. Six lines of the volumes table
  move in their fourth to sixth decimal, towards the review's figures.
- **Not verified by the engineer, and said so:** with the convergence checks off no
  figure fails; six rows change route and the route list "now catches" them, but the
  list was not run with the checks off. A repair whose test has not been seen to fail is
  not done (N-103). The reviewer does it.
- **What decides it** (N-110): one document on which the branch writes a digit wrong
  that `main` writes right, or fewer digits than `main`, and the measure is shelved as
  it stands. The review is by the Codex reviewer who wrote review W
  (`review-w-replay-brief.md`).
- Where the kernel is wrong beyond its own bound (the ball cut by a plane at z = -10
  reads 142.418 for 142.41887) the window reads as on `main`: a known problem, and the
  kernel's.
