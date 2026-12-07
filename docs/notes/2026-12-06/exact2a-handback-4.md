# `exact2a`: hand-back after the merge of `main` (in hand by 17:44; head `05985eac`)

From the engineer of `exact2a` (worktree `.worktrees/v015`), sent back at 13:36 after
review Z's third read found the head clean and the trial merge red on one fixture
(`review-z3-exact2a.md`).

**Can this be merged: Yes.** Head 05985eac.

**Merge.** Merge commit 3d73bd62 (main 8db1c5a6 into 3fbb9351). The only conflict was
CHANGELOG.md. I kept every section under v0.34.2: step2's, then refreshflake2's, then
mine. Both sides changed `crates/engine/src/lib.rs`, which auto-merged. No other file I
changed was touched by main.

**lever-firstround.** Reproduced first: "same-version save changed the original bytes",
with 1 file failed.
- Sketch 1: point 1 is Coincident with the fixed point 2 and was stored 3.06e-11 mm off
  it.
- Sketch 2: point 1 is Coincident, through point 4, with the fixed point 5 and was stored
  7.50e-11 mm off it.
- So it is two relations that put one point at one place, stored as two numbers by the
  older build. That is N-119's reason and no other.
- Each point is now stored at the fixed place. Sketch 1's points 3, 6, 7, 8 and 9 (the 80
  mm distance and the tangent arcs' ends) are then solved on to the floor: 14 numbers.
- The file is now held in `MOVING_FIXTURES` by name, to its own text within
  7.496225862269057e-11 mm, and to a save that reopens as itself (05985eac).
- The other `.solid` files main added since 46549ded: 36 (by-hand-11, review-af-2,
  seedfail). All pass, so no other file is held. The round trip is now 377 product, 800
  old, 0 failed.

**Question 3.** A temporary probe, since removed, shows Sketch 3's stock projection
prepares a copy of the history. That evaluates Sketch 2 again, so one pass is Sketch 2
twice and Sketch 3 once: 3. The Fillet's `resolve_face` prepares the history once more:
3 more, so 6. Main repeats the same three reference solves; the branch adds one settle to
each. The repeats could be removed by keeping each evaluation's result for the length of
one build, shared by the nested preparations. I did not build that.

**Runs on 05985eac** (logs in `exact2/f7/m-*.log` in the scratchpad):
- Model: 820 passed, 0 failed, 4 ignored.
- Model with SOLID_SKETCH_COMPARE=1: 820 passed, 0 failed, 4 ignored.
- Engine: 451 passed, 0 failed.
- App: 952 passed, 0 failed, 4 ignored.
- Volumes: "39 bodies compared, 0 not compared, all as recorded".
- Demos: "30 passed, 0 did not".

## The architect's read of the delta (17:44), in place of a reviewer's round

- `3fbb9351..05985eac` is the merge of `main` and one commit. The merge resolved
  `CHANGELOG.md` by hand (the three sections of v0.34.2 in order: step2, refreshflake2,
  exact2a); `crates/engine/src/lib.rs` merged by itself, one line from each side.
- `05985eac` changes one file, `crates/model/tests/old_files/mod.rs`: a list
  `MOVING_FIXTURES` of one entry, `lever-firstround.solid` with its measured largest move
  (7.496e-11 mm), read by the same function that holds the twelve moving cells, which
  review Z's third read confirmed. The reason is said in the list's comment and is
  N-119's: two relations that put one point at one place, stored as two numbers by the
  build before.
- The whole evidence was run on `05985eac`, which holds `main` as of `8db1c5a6`. `main`
  has since gained only notes, decisions and the roadmap, and seven parts under
  `docs/notes/` saved by `sketch9`'s builds; so the one thing the merged tree can show
  that `05985eac` did not is those seven parts under the model's file tests. Run by me on
  the merged tree before the merge is committed (below).
- Noted for the solver's engineer, not built: one build of the lever evaluates its two
  referring sketches six times (nested preparations of the history); keeping each
  evaluation for the length of one build would remove the repeats.

## Merged (17:46)

On the merged tree (`main` `71ae6ef7` with `exact2a` `05985eac`), before the merge was
committed, the model's `opens_as_main` gave 3 passed and `sketch_file_roundtrip` 7 passed,
0 failed (the seven parts of reviews AF's third to fifth reads among the files it reads;
log `premerge-exact2a.out` in the scratchpad). Merged with `git merge --no-ff`.

For the branches still out (`sketch9`, `step3`, `refgone`, `status1`): each merges
`main` before its own merge and runs the model's file tests, because a `.solid` fixture
saved by a build without the settle can now fail the bytes check.
