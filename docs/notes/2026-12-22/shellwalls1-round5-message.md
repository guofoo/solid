# `shellwalls1` round 5: the message to the engineer (Opus, by a resume), 2026-12-22

shellwalls1 round 5: review DE found round 4 not clean on four things; what round 4 repaired holds.

It is now 2026-12-22. The reviewer's report is `docs/notes/2026-12-22/review-de-shellwalls1-report.md` on `main`, with its saved documents, probes and outputs in `review-de-shellwalls1-evidence/` beside it (`git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-22/review-de-shellwalls1-report.md`). Its folder, to read and copy from: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/`. Your worktree is as you left it: `/Users/edwardtan/git/solid-new/.worktrees/new/shellW`, branch `shellwalls1`, head `fc361e7e`, clean.

Where the report says "`main`" it means `a74094ab`, the tree its trial was cut on. Since 03:23 today `main` holds your round 3 (and rounds 1 and 2 of `shelldrop1`).

## What held

- Review CW's two findings, replayed whole: 1,152 and 3,584 rows, none bad; the moved-and-joined document inside its step.
- The L that lost a strip of its wall: 1,716 rows on five stocks at eight places, none bad.
- Seven take-outs red, each alone. The count at the final place alone stays green because the others overlap it, as you said.
- The app's `world_centre` holds what `oblique_support_planes` is for. `mass_properties::`: 40 passed.
- Five ordinary parts, sketched and moved, out to 100 m: no figure coarser than before.

## The findings, and what is ruled

**1 and 2. A body that went out and came back is written wrong.** Both on real saved documents, on both engines, with no Place and no Mirror in them:

- A Shell, a Linear Pattern of 2 at a spacing of `p`, a Cut that removes the seed, a Pattern of the whole body by `−p`, an Intersect that keeps what came back: 7677.776 at a step of 0.001 for 7677.6 at `p` = 4.58e10 mm; 3 steps off already at 1e9.
- A small cube at `[p, p, p]` joined as the stock with a Shell at the origin, then a Cut that erases the cube: `boolean_in_stock_frame` took the Shell to the cube's frame and back. 7677.48 at a step of 0.01 at 1e10; 2 steps off at 3.35e8.

Round 4 took the count off the Pattern and the Boolean's frame on the argument that the result's box spans the far place. It does until something removes what stood there.

Ruled:

- **The class is every step that works a body's corners out again at another place**, on both routes, the triangles' and the exact one. List them from the source: every `Solid` whose lowering moves coordinates, every helper that changes frame. A Place, a Mirror, each copy of a Pattern (linear, circular, grid; of a body and of a feature), the Boolean's stock frame for every body it takes there and back, and whatever else you find.
- **Each counts where it puts the body**, as Place and Mirror do today. No step is left out because a later box is expected to span it.
- **It costs nothing near the origin**: a Pattern at an ordinary spacing and a Boolean of bodies that stand together count a reach that is the body's own. Show it: the five ordinary parts of the reviewer's item 5, patterned and combined within 100 m, write the steps they write on `main` (`34a15111` or later).

**3. A red guard.** `tests::seam::every_bounded_writer_has_a_digit_table` fails on the trial (`app/src/tests/seam.rs:428`): your new test in `app/src/mass_properties/about/walls.rs`, `a_shell_placed_far_and_turned_is_written_within_its_step_where_it_stands`, calls `.shown(` twice and the guard reads that file as product code. The guard is not changed. The test reads the written text, as the first test of that file does.

**4. A moved exact body pays for its own size.** Within 100 m of the origin:

| Body | Before | Round 4 |
|---|---|---|
| A 4 m Box moved 100 mm | step 0.001 | 0.01 |
| A 2 m Box moved 100 m | step 0.001 | 0.01 |
| An 8 × 6 × 4 m L, wall 0.057, moved 12.3 m | 8207857.04, right | 8207857.0 |

The cause is `moved_through` (`crates/engine/src/exact.rs`): it charges `rounding_at(reach, size)`, and the `4ε × size` in it grows with the body and not with the distance.

Ruled:

- **A move of an exact body is charged what the move rounds**: its coordinates at the places it stands, `√3/2 ε × reach`, and for a turn its six roundings. `4ε × size` is what a construction works out about a body's middle; a move works nothing out about it. That term stays on the triangles' route.
- Check this, do not take it. If the kernel's move does work something out across the body, say what and where, and charge that.
- Measure it: on exact bodies moved, mirrored and turned, the largest share of the charge that a miss uses. A margin of two or more.
- The three rows above write what they wrote before. A sweep of exact bodies of 1 m to 10 m moved within 100 m: every step that is coarser than on `main`, with its cause.
- `fitted.standing` keeps its name and its meaning. Stage 4 of `exactdoubt1` (`02adaa7d`, built on your `fc361e7e`, in review) adds its own term beside it in `Mesh::volume_error` and merges after this round. Do not merge it.

## The table that holds it

Generated from the list of the class, of real documents, asserting on the written figure against a hand figure:

- for every step of the list: the body sent out by it, what stayed out there removed (a Cut, an Intersect), and the body brought back by the same kind of step and by another;
- at places from 1e8 to 5.5e12 mm, on both engines, exact wherever the kernel builds it;
- the reviewer's six documents are rows;
- red on `fc361e7e`: the count of rows red and one panic line.

## First, the merge with `main`

`git merge main`: a merge commit, no rebase. No conflict is expected; `app/src/mass_properties/about/walls.rs` was changed on both sides and merges by itself. Read what merged there and say what you checked. Round 5 is built on the merged head.

## Not in this round

- **The Pattern's proposed spacing far out** (the reviewer's item 6: `app/src/patterns.rs:125` and `crates/engine/src/repeat.rs:111` read the single-precision box; from 10,000 km out the proposal is too small). Queued as `patternfar1`.
- **"Try a thinner wall" at the far refusal**, where a thinner wall is worse. It joins `shellsay1`.
- **The changelog.** The reviewer lists five passages. I word them at the merge.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start a run of the app's tests only on a count of 0 or 1; a refusal is waited out. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write to measure keeps to four threads.

- Owed: the engine's whole crate; the model's `shell_documents` and `shell_walls` and every model test crate you touch; the app's `mass_properties::` and `export::` modules and all 25 filters of `docs/notes/2026-12-20/app-source-guards.txt`; `tools/gate/volumes.sh`.
- Each take-out alone: red, restored, green. Round 4's seven once more on the new head.
- Every written figure that moves is searched through the whole repository, `app/` and `demos/` included.
- Not owed: the model's whole crate, the kernel's crates and the demos. They run on another machine.

## The hand-back

Your last message, as before. First anything you found yourself. Then: how you resolved the merge; the list of the class with where each step is counted; the exact route's charge, what you checked about the kernel's move and the measured margin; the three rows and the sweep; the cost near the origin; the table's rows with the count red on `fc361e7e`; the guard; each take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline fc361e7e..HEAD`; `git status --short`; and that nothing of yours is still running.
