# A short read of `chamferweld2`'s join with the batch (`12cf659a`). To a fresh reviewer of another kind than its engineer, 2026-12-23 (decisions N-755, N-751, N-717, N-101, N-103)

Forty minutes. You wrote none of this code. The engineer is a Codex agent; you are not.

## What it is

`chamferweld2` charges a Chamfer that the exact kernel welds to a nearby edge (law W). Its second read (`notes/review-dw-chamferweld2-second-read-report.md`) was not clean on two findings. The first does not hold the merge and has gone to another branch. The second did: the branch's own test `trim::fitted_trim_and_weld_add` (`crates/model/tests/chamfer_weld/trim.rs`) was red once the branch stood on the batch in front of it (`ready22z`, `125aaa39`), because that batch's law R sends some of the test's Chamfers to triangles, and the red test hid one of the branch's take-outs.

The engineer's join round (`notes/chamferweld2-join-report-codex.md`, tables in `notes/chamferweld2-join-evidence/`): `ready22z` merged into the branch as `6c99c96c`, then one commit, `12cf659a`, which changes that test file alone: each of the seven gaps is pinned to its route (three from triangles, four exact) and every reading is asserted raw and as written.

Checked by the architect already, and not asked again: the merge commit's tree is git's own join of `6f50c75b` and `125aaa39`; the head changes the one test file over it; the head's code is the code the second read ran, but for that file.

## Asked

1. **Read the test's change** (`git diff 6c99c96c 12cf659a`). Do the pins assert what the report says? Is the figure by hand in the test worked from the document's own numbers, with nothing read from the engine? Is any assertion weaker than the one it replaces (the old test collected misses of volume, area and centre and asserted there were none)?

2. **Run it.** `trim::fitted_trim_and_weld_add` alone on the trial: green. Then the take-out the red test had hidden (`notes/chamferweld2-round4-evidence/` has `out-max.diff`, or the copy the join's report names as `r4/out-max.diff`: the sum of the two doubts changed to their maximum): the test is red, at which line and with which message; restored; green.

3. **The three triangle rows by your own arithmetic.** The stock is in the test: a V-notch with a half-round boss and a cross-bore, the Chamfer on the notch's bottom edge at Size 2 + gap. For the gaps -45, -30 and -10 nm, work the volume, the area and the centre by hand (a program of your own, not the test's code), and compare with the engineer's `figures.tsv`: each raw figure within its doubt, each written figure within its step.

4. **The routes on the batch alone.** The report says the batch takes the same three gaps to triangles without the branch. Show it on the base tree with a probe of your own, or say why the second read's tables (`notes/review-dw-second-read-evidence/`, the rows `curved_inside_fitted_trim_*`) already show it.

5. **One step to the side:** gaps of -5 nm and -60 nm (one each side of the pinned three) on the trial: route, the five readings, each against your hand figure.

## The verdict

"Clean" if nothing is lost and no part or number is wrong; otherwise what is wrong, with the document. List every probe you did not run.
