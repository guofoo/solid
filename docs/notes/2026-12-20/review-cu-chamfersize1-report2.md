# Review CU, second read of chamfersize1 round 6 on the trial `d14a3696` and `main` `aa108658`: the reviewer's report (Opus, 11:05:50 to 11:11:10), 2026-12-20

(Saved whole by the architect from the reviewer's hand-back, which is its only copy. The
message it answers is `review-cu-chamfersize1-second-read-message.md`.)

Not clean

Review CU, second read of `chamfersize1` round 6. The trial is `reviewS` at d14a3696 and `main` is `reviewSm` at aa108658. I read from 11:05:50 to 11:11:10 PST (times from `date`). Logs and probes are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/r2/ (called S/ below); windows and pictures are in .../review-cu/win/. Every figure below comes from a command's own output.

Round 6's tests do what was asked of them. The read is not clean because of finding 1: a part that builds on `main` fails on the trial.

## Finding 1 (wrong part, not on `main`): a Chamfer picked on the Fillet's arc of a leaning wall fails on the trial with a false instruction. It builds exact on `main`.

**What I did.** I built the flat Loft (16x8 to 30x15 over 40) with Fillet 2 on its bottom +Z edge, as in the six cells. On the exact Fillet body I looked up each chain edge with `edge_at`, then used that edge's own `middle` as the pick: this is the point the app stores when the edge is clicked. I added Chamfer 1 on those picks (S/chain2-*.log), saved the parts, and opened them in hidden windows (S/windows-chain.txt).

| Picks | `main` | Trial |
|---|---|---|
| Arc middle only | exact, 10873.374203 mm³ | ERR "The edge is no longer at the stored point. Pick it again." |
| All three middles (corner, arc, bottom) | exact, 10873.374203 mm³ | same ERR |
| Bottom middle only | exact, 10873.374203 mm³ | about 10892.397: only the bottom edge is cut, the corner edge and the arc stay sharp, varying-angle reason given |

`main` cuts the whole chain in every row.

**What a person sees** (the all-three-picks part, hidden windows):
- `main`, Part 1: "30 x 40 x 15 mm, volume 10873.37 mm3"; Chamfer 1: "3 edges picked".
- Trial, status bar: "Selected Part 1. Chamfer 1 failed. The edge is no longer at the stored point. Pick it again. Showing Fillet 1".
- Trial, Part 1: "volume 10895.396 mm3", which is the Fillet body with no Chamfer at all.
- Trial, Properties: "...Press Use Pick, then click the new edges...". The arc-only part reads the same.

**Why it is wrong.** The edge is there, at that point, so the sentence is false. A new click on the arc would give the same middle. I did not try the re-pick by hand (listed below).

**How it comes about.**
- The exact refusal hands the build to the triangle route.
- The triangle route cannot resolve an arc pick on this stock. `main`'s triangle route fails the same way (`main` tris: the same ERR), but on `main` this body is exact, so nobody reaches it.
- `chamferabout1`'s check ("a picked edge stays unchanged") is never reached; the build fails earlier.

**What the changelog misses.** No sentence in either entry says that a Chamfer whose picks include the Fillet's arc now fails, or that a bottom-edge pick now cuts the bottom edge alone. The text speaks only of a saved part opening "about" with the picked edge cut.

## Finding 2 (the record): the new sentences say the Fillet's arc is left sharp; most of it is cut

The changelog's saved-part passage, its Still-open line, and the comments in `about.rs` all say "the Fillet's arc and the edge beyond it ... are left sharp". They are not.

**What the trial builds.** The bevel plane of the picked edge carries on across the Fillet and cuts the arc from arc angle 25.0031° (y = 0.187430, z = 3.012693) up to 84.9994° (y = 1.825666). That is 2.094265 mm of the arc's 2.967037 mm. Only the lowest 0.87 mm of the arc and the bottom +X edge stay sharp.

**How I know** (my slice integrator, S/../slices.py, as run in this read):

| Body | Volume (mm³) | Area (mm²) |
|---|---|---|
| Plane carried onto the Fillet | 10875.453024 | 3322.755497 |
| Bevel stopped at the picked edge's end | 10875.949105 | 3323.634626 |
| Trial's body, as built | 10875.444089 | — |

The trial's body is the first of these. The engineer's own words "carried down until it runs out on the Fillet" are right, and so is the helper's hand.

**What would be true.** For example: "the bevel of the picked edge runs on across the Fillet until it runs out, about two thirds of the way down its arc; the rest of the arc and the edge beyond it are left sharp."

The window figures the passage quotes are true: `main` reads "volume 10126.35 mm3" and the trial "about 10100 mm3" (S/windows-together.txt).

## What held

**The uncut-edge helper** (`assert_bottom_plus_x_edge_uncut`). I copied its predicate into a probe (S/uncut-*.log):
- It passes on every uncut mesh at the origin, at k = 1, 2 and 0.37, on both the two- and three-section builds, and on BPair and BTrio.
- It fails on `main`'s cut meshes: max_x 7.1598 at k = 1, 14.3196 at k = 2, 2.6491 at k = 0.37, and on together #6 and #7.
- It is tied to the origin. An uncut body moved to (1000, -700, 2500), or to (-3000, 1500, 400) at k = 2, makes it fail with max_x = -inf. That is a red for the wrong reason, but the test only builds at the origin, so no result in the test is wrong today.

**The twin tolerance** (1e-4·k³):
- The smallest gap between the two laws on any row is Side, 0.603 mm³, which is about 6,000 tolerances.
- The largest gap between twin and hand that I have measured is the flat Fillet, 3.7e-6 at k = 1. The other moved rows are 1.4e-7 or less.
- No wrong figure near the right one would pass unless it were within 1e-4.

**The four take-outs are now all red on content.**

**Two Chamfer branches together.** The trial builds both Chamfer branches together with no conflict.

**`main`'s builds are unchanged by `chamferabout1`:** the six-cell builds and the together part read as in my first read.

## Take-outs (trial, each alone, restored with `git checkout` after each)

| Take-out | Count | Exit | Result | Panic line |
|---|---|---|---|---|
| Round figure back to 63.71602470688 | 0 | 101 | `interpolated` FAILED, `review_bq` ok | about.rs:420: "R1Chamfer exact twin 17086.942805904 vs 17068.435912869 (tol 0.0001)" |
| All four old figures | 0 | 101 | both FAILED | about.rs:489: "BChamfer exact twin 10891.781651016 vs 10888.945189900 (tol 0.0001)"; about.rs:420: "F1Chamfer exact twin 10891.781651016 vs 10888.945189900 (tol 0.0001)" |
| Bottom alone | 0 | 101 | `interpolated` FAILED | about.rs:420: "F1Bottom exact twin 10898.639226815 vs 10899.930543519 (tol 0.0001)" |
| Side alone | 0 | 101 | both FAILED | about.rs:489: "BSide exact twin 10886.289750018 vs 10886.893046674 (tol 0.0001)"; about.rs:420: "F1Side exact twin ... vs 10886.893046674" |

Only `review_bq` stays green when the round figure alone is taken out, because none of its cells is round.

## Runs

Every cargo command had `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground.

| Run | Count | Exit | Passed | Failed | Ignored | Time |
|---|---|---|---|---|---|---|
| The two tests on the trial | 0 | 0 | 2 | 0 | 0 | 21.88 s (11:06:21–11:06:43) |
| Take-out: round alone | 0 | 101 | 1 | 1 | 0 | 1.99 s |
| Take-out: all four | 0 | 101 | 0 | 2 | 0 | 0.08 s |
| Take-out: Bottom alone | 0 | 101 | 1 | 1 | 0 | 0.37 s |
| Take-out: Side alone | 0 | 101 | 0 | 2 | 0 | 0.35 s |
| Seven guards on the trial | 0 | 0 | 49 | 0 | 0 | 23.92 s |

Other runs, none of them the app's test binary:
- `cargo build -p solid -p solid-remote-client` in `main`: exit 0, 5.06 s.
- Model-crate probes, each copied in and removed after: `review_cu_uncut` on the trial 0.36 s and on `main` 1.47 s; `review_cu_chain` 0.14 s and 0.37 s; `review_cu_chain2` 0.10 s and 0.26 s. All exit 0.

## Windows

Seven hidden windows, each with private data and lock folders, on copies of the parts:
- together: once on `main` and once on the trial for Properties, then once on each for the Right-view grabs (S/../win/r2mr-right.png, r2tr-right.png);
- the all-three-picks part on `main` and on the trial;
- the arc-only part on the trial.

Each ended with the remote client's quit ({"ok":1}), the app exiting 0, and pgrep showing it gone.

## Probes not run

- Re-picking the arc by hand in the trial's window after "Pick it again".
- A chain picked on the round Loft, and a leaning-prism Fillet chain other than this Loft.
- The whole crates and the demos, which were not mine to run.
- The tracked-parts sweep again: round 6 touches only `CHANGELOG.md` and `about.rs`.

## Worktrees

`git status --short` is empty in both `reviewS` (d14a3696) and `reviewSm` (aa108658). No process of mine is running.
