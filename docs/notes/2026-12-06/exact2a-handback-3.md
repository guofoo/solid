# `exact2a`: hand-back of its whole runs and the five questions (in hand by 12:50)

From the engineer of `exact2a` (worktree `.worktrees/v015`), after "go on" at 08:30:
`main` merged into the branch, the runs owed, the five questions of the delta read.

**Can this be merged: Yes.** Head `3fbb9351` contains main `46549ded`. The merge was
clean (`ad440c94`).

**Runs.** Each log has the commit at its top and is in the scratchpad under `exact2/f7/`.
- Engine, `r-engine.log` (on `0d4aece5`): 449 passed, 0 failed. No engine file has
  changed since.
- Model plain, `r-model2.log`: 817 passed, 0 failed, 4 ignored.
- Model with `SOLID_SKETCH_COMPARE=1`, `r-model-compare.log`: 817 passed, 0 failed, 4
  ignored.
- App, `r-app.log`: 941 passed, 0 failed, 4 ignored.
- Volumes, `r-volumes.log`: "39 bodies compared, 0 not compared, all as recorded".
- Demos, `r-demos.log` (the 30 that sketch or drag): "30 passed, 0 did not".

**What the first model run caught.** It failed 43 of main's new notes. They come from
by-hand-10 and review-ab. Each is an older-version file or one that opening changes, so
its save cannot match its own text. Main exempts exactly these from the own-bytes check,
and `3fbb9351` now does the same. They are still held to a save that reopens as itself
and to a pose move under 1e-6. After that: 376 product, 764 old, 0 failed.

**(a)** In `edit_sketch` the settle runs after every check. A refused edit therefore
settles nothing and changes nothing, since the whole candidate is dropped. settle_cost
shows this: every refused or trial row has 0 settles.

**(b)** The checks are re-run on the settled pose (`dc889a8a`), and so is outline
validation. If one fails, the solved pose is kept. No test fails with this taken out: I
found no case where the settle breaks a check.

**(c)** It settles once per evaluation of a sketch that follows the part. In builds that
is on the display worker "solid-preview". In a repick it is on the editing thread. Seen
by `a_held_arc_is_refreshed_whole_or_not_at_all` in `r-engine.log`.

**(d)** The 288 opens-as-main cells became "old" files, held only to within 1e-6 of
main's save. Now only the 12 that actually move are old. The other 276 are back under the
exact-bytes check: 50 + 276 = 326. Main's notes then took the count to 376.

**(e)** Three rows (the three channel files), all true by the judge in
`the_channels_angle_5_sentences_are_judged` (fully_fixed_edits, passed). Main's three
12+ rows were false: they named Angles 2, 6 and 8.

**What is left.** The 12- sentence naming Length 7, listed in the changelog as a known
problem.

## The architect's reading (12:50)

- The runs were made on a head that holds `main` as of `46549ded`. `main` has since
  taken `step2` (the kernel's seam reading, the engine's `exact/step.rs`, the model's
  step tests), `refreshflake2` (the app) and the 32 parts of the eleventh by-hand
  session in the notes. A trial merge of `main` (b58f70b7) and `3fbb9351` conflicts in
  the changelog only (tree `5050af046dc39f6d021fbb7788d540c86d405dbc`). The first model run on this branch failed on
  parts that had come into the notes; the eleventh session's parts have not met this
  branch's corpus tests yet. So the reviewer runs the model's two file tests on the
  trial-merged tree, plain and with the comparison (N-130), and the whole suites on the
  merged tree are run at the integration (N-069, N-103).
- (b) has no test that fails with it out ("I found no case where the settle breaks a
  check"): the re-check is a guard with nothing shown to guard against. The reviewer
  tries to make the case; if there is none it stays as a guard and is said so.
- To reviewer Z for the delta read (`798c311f..3fbb9351`).
