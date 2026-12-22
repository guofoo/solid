# `exactdoubt1` stage 4 with `centretiny1`, on the batch `ready22b`: the second merge. The message to the engineer (Codex, by a resume), 2026-12-22 (decisions N-677, N-686)

Your union is ruled (N-677): both charges are needed, neither is paid twice, the cost stands and your two test changes stand. `shellwalls1` has since been merged with `main` and `chamfersize1`, has gone on, and is cut into a batch that is queued for its whole run. Merge that batch and say whether the union still holds on it.

## What is new on the other side since `40d617b9`

The batch is the branch `ready22b` (`31465347`): today's `main` with `chamfersize1` round 10, `shellwalls1` (`21b00369`), `shelldrop1` and `propswrap1b`. Git merges it into `centretiny1` with no conflict, and no file was changed on both sides since `40d617b9`. What it brings that meets yours:

- **`main`**: two more ends of an exact attempt, `Approximation::WorkerStart` and `WorkerStopped`.
- **`chamfersize1`**: a Chamfer whose exact attempt fails is built by a chain of four links (`crates/engine/src/mesh_engine.rs`), with the facade's `ops::chamfer_as_before` behind the third.
- **`shellwalls1`'s merge with it** (`notes-union2/shellwalls1-merge-chamfersize1-report-opus.md`): each link that cuts in triangles counts the moves where it puts the body (`Exact::triangles_moved`). 44 rows hold it: `a_chamfer_through_each_link_sent_out_and_brought_back_is_written_within_its_step` in `crates/model/tests/chamfer_runs.rs`.
- **Its go-on** (`notes-union2/shellwalls1-counts-goon-report-opus.md`), tests only: four counts pinned by pairs of documents that differ in one step, the gap of the two doubts held against a hand figure (Revolve and Hole in `shell_documents/round_trips.rs`; the stock's count in links 2 and 3 in `chamfer_runs.rs`, link 3 held to a quarter).
- **`chamfersize1` round 10** (`notes-union2/chamfersize1-round10-report-opus.md`): the worker's two ends stay out of the chain.
- **`shelldrop1`**: the facade's `shell_check.rs` and the engine's `tests/shell_far.rs`. **`propswrap1b`**: the app alone.

## What to do

1. **Merge.** In your worktree, on `centretiny1`: `git merge ready22b`. A merge commit, no rebase. Read what merged in `exact.rs`, `mesh_engine.rs`, `digits.rs` and `finish.rs`, and say what you checked.
2. **Both sides' tests on the union.** Yours as before (`shell_flat`, `crossing_bores`, the engine's `digits::tests`); the other side's: the engine's whole crate, the model's `shell_documents`, `shell_walls` and `chamfer_runs`. For each test that goes red: the row, both figures, the truth by hand, and which law is right there. I expect the go-on's pins to be the ones at risk: each holds the gap of two doubts against a hand figure to 1e-4, and your term adds to the doubt of both documents of a pair. An expectation that your law moves is changed in a commit of its own that says so; no test is dropped and no assertion is weakened beyond that row.
3. **The links under your term.** A Chamfer built by link 2, 3 or 4 is a body from triangles, and the body before it is exact and pays your `4ε × reach × area`. Where link 2 cuts on the exact body's triangles, which doubt does the result carry: is your term in it once, twice or not at all? Reason it first, then measure on the 44 rows: the miss against the allowance, with your term and with it taken out.
4. **The comment on `moved_through`** (`crates/engine/src/exact.rs`). It names `EXACT_ROUNDING` and `tests/exact_moves.rs`. Make it say what is true on the union. No product line changes with it.
5. **Take-outs on the union.** Your four; and of the other side's, the stock's count in link 2 and in link 3. Each alone, restored after. One that turns green because the other side's term now covers it is reported as that, with the row.
6. **Runs.** The engine's whole crate; the model's `shell_documents`, `shell_walls` and `chamfer_runs`; `tools/gate/volumes.sh`. The app's tests are not yours to run: say which of them touch what changed.

The batch's reviews and its whole run are not in. If it changes before it merges, I send you the difference.

## How

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time, in the foreground; an exact build with `MeshEngine::build_within` and 120 s of CPU; a program of yours keeps to four threads. No app, no window. Nothing under `vendor/` changes by your hand.

## The report

`report7.md` in your folder, and your last message the same text. First, in a paragraph: does the union hold both laws on the batch, and what you changed. Then items 1 to 6, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline --first-parent 0baec710..HEAD`, `git status --short`, and that nothing of yours is still running.
