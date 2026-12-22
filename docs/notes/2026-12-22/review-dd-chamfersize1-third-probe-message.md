# Review DD, a short probe after the second read: are findings 2 and 3 `main`'s too? The message, 2026-12-22

Your second read is in and saved. One question decides what happens to findings 2 and 3: does `main` do the same where it can be asked? This is a measurement of minutes, not a third read.

## What I read in your tables

Finding 1 is `main`'s as well. In `follow.tsv`, of 108 rows none has the truth inside `main`'s doubt and outside the trial's; 39 miss on both, 18 miss on both on plain triangles, and four that miss on `main` are held on the trial. Say if that reading is wrong.

## A. Finding 3 on `main`

The rows of `width3.tsv` are edges of 60° to 170°, where `main` cuts by another law, so `main` cannot be asked there. Ask it where both laws cut the same and where its own law comes as close.

1. **Right angles.** A face 1.5 mm wide beside a 90° edge, with a straight neighbour and with a curved one, height 200. Size 1.49995, 1.49999, 1.5 and 1.50001; and a face 1.50000667 wide with Size 1.5. On both trees: exact or not, the volume against your hand figure, the doubt.
2. **`main`'s own near fit.** An edge of 120° and one of 150° beside a face 1.5 mm wide. Choose Size so that `main`'s rail, by `main`'s law, lands 5e-5 and 1e-5 mm short of the next corner. On `reviewSm` alone, against a hand figure by `main`'s law.
3. **Where the sliver goes.** On one missing row of each tree: is it missing from the body (count the faces and the vertices, and say where the rail ends) or only from the figure? On the trial: what did the rail measurement see on that face, a rail off Size or no rail, and which line lets the cut stand?

## B. Finding 2 on `main`

Your recipe's picture has zero-area triangles after it is placed 100 m out and patterned. Is that the chain's, or any body's there?

1. On both trees, a body that takes the plain triangle route and has a feature of about 0.01 mm (a step, or a Fillet beside a near-fit Chamfer that `main` builds by triangles), all three position fields 100000, patterned twice along X at 60: zero-area triangles, edges used more than twice and unbalanced edges in the displayed single-precision mesh.
2. The same for a body that is exact near the origin: is it still shown exact out there on each tree, or does the triangle check send it to triangles?
3. The same recipe as your finding at the origin (no placement), on the trial: is its picture clean?

## How

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time, the engine and the model only, no app and no window, 120 s of CPU for a build. No change is left in either tree.

## The report

`read3/report.md` in your folder, and your last message the same text. Its first two lines: for finding 3 and for finding 2, "`main`'s too" or "the trial's alone", each with the one row that shows it. Then A and B with their rows, the runs with their starts from `date`, what you did not run, both `git status --short`, and that nothing of yours is still running.
