# `exactdoubt1` stage 4 with `centretiny1`, on `shellwalls1` round 5: the message to the engineer (Codex, by a resume), 2026-12-22 (decision N-674)

Stage 4 and the centre's repair are reviewed and ruled clean for the merge; they stand on round 4 of `shellwalls1`, and round 5 is now handed back. Merge its head and measure the two together.

## Where things stand

- **Review DH** read your `02adaa7d` and `881d6c4a` on one trial (`notes-union/review-dh-exactdoubt1-s4-report.md`). On 177 exact bodies of its own the before writes 30 volumes outside their step and 7 centres wrong, the trial none; your four take-outs are red; the app's modules pass. Its one finding is a cost: two 1 m cubes cut into combs of 350 and 250 teeth write a step of 0.01 where the before wrote 0.001. Ruled (N-673): clean for the merge, the factor stays 4, the cost is said in the changelog.
- **`shellwalls1` round 5** is `40d617b9` on the branch `shellwalls1` (`notes-union/shellwalls1-round5-report-opus.md`; what it was asked is `notes-union/shellwalls1-round5-message.md`). It is in review. What it changed that meets yours:
  - `moved_through` (`crates/engine/src/exact.rs`): a move of an exact body is charged what the move rounds, where its coordinates land (a translation `√3/2 ε × reach`, a mirror's subtraction, a turn's six roundings), along the worst path of the recipe. The `4ε × size` it charged before is gone from the exact route. `fitted.standing` keeps its name and meaning.
  - `count_moves` (`crates/engine/src/mesh_engine.rs`) and `Blend.moves` (`crates/engine/src/finish.rs`) on the route from triangles: every step that puts a body elsewhere counts.
  - Tests: `crates/model/tests/shell_documents/round_trips.rs` (356 rows) and, in `moves.rs`, `a_moved_exact_body_pays_for_its_move_and_not_for_its_size`, which pins four steps: a 4 m Box moved 100 mm at 0.01, a 2 m Box moved 100 m at 0.001, an 8 × 6 × 4 m L shelled and moved 12.3 m at 0.01, 32 Boxes 3 m apart at 0.001.

## What to do

1. **Merge.** In your worktree, on `centretiny1`: `git merge shellwalls1` (its head is `40d617b9`). A merge commit, no rebase. Git reports no conflict. Read what merged in `digits.rs`, `exact.rs` and `finish_spread.rs` and say what you checked.
2. **One rounding or two?** On the union a moved exact body pays round 5's charge for the move and stage 4's `4ε × reach × area` for where its faces stand. Reason it from what each measures: is any rounding paid twice? Then measure: exact bodies moved, mirrored, turned, and out and back, 1e3 to 1e10 mm, the miss against the union's allowance, and against the allowance with each of the two terms taken out. If one term holds every row without the other, say so and by what margin.
3. **Both sides' tests on the union.** Yours (`shell_flat`, `crossing_bores`, the engine's `digits::tests`) and round 5's (`shell_documents`, `shell_walls`, the engine's whole crate). I expect some of round 5's pinned steps to be coarser under your term: by my arithmetic the 2 m Box 100 m out cannot hold 0.001 under `4ε × reach × area`. For each test that goes red: the row, both figures, the truth by hand, and which law is right there. An expectation that the other side's law moves is changed in a commit of its own that says so; no test is dropped and no assertion is weakened beyond that row.
4. **The cost of the union.** Review DH's cost rows (`notes-union/dh/probe2.rs`, `probe2_trial.tsv`, `score_probe2.py`) and round 5's sweep and ordinary parts (its report, items 5 and 6): every step that is coarser on the union than on either side alone, with its cause; and whether any body up to 1 m within its own diagonal of the origin, other than the two combs, loses a digit.
5. **Take-outs on the union.** Your four and round 5's five, each alone. One that turns green because the other side's term now covers it is reported as that, with the row.
6. **Runs.** The engine's whole crate; the model's `shell_documents` and `shell_walls`; `tools/gate/volumes.sh`. The app's tests are not yours to run: say which of them touch what you changed.

## How

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time, in the foreground; an exact build with `MeshEngine::build_within` and 120 s of CPU; a program of yours keeps to four threads. No app, no window. Nothing under `vendor/` changes.

## The report

`report6.md` in your folder, and your last message the same text. First, in a paragraph: does the union hold both laws, what it costs, and what you changed. Then items 1 to 6, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline --first-parent 881d6c4a..HEAD`, `git status --short`, and that nothing of yours is still running.
