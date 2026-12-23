# Review DZ, the second read: the join of `mitretopo2` with the batch in front, and four pins. To review DZ's reviewer (Opus), 2026-12-23 (decisions N-745, N-746, N-749, N-679, N-101, N-103, N-069)

Your review of `mitretopo2` at `bc23d1ec` was clean (N-745). One thing has happened since, and it is yours to read a second time.

## What happened

The batch in front, `ready22z` (`125aaa39`: `main` with `shellflush2` and `chamferflare2`), carries a test of the model, `shell_flush`, that pins four Shells as refused in law M's sentence: on that batch nothing can verify their inner corners. Git joins `mitretopo2` with the batch without a conflict, and I took that for the end of it (N-745 b). It was not: on the joined tree the cutter of `mitretopo2` builds those four rows from triangles, and the test is red on its four pins (N-746). The join went back to the engineer (Codex) for one round: the four rows shown at their figures before a pin moved, then the pins and nothing else.

Its head is `00765221`, a merge of `bc23d1ec` and `125aaa39`. I checked one thing myself: against git's own join of the two, the merge commit changes `crates/model/tests/shell_flush/main.rs` alone, 13 lines in and 6 out. Its report is `notes/mitretopo2-join-report-codex.md`; its logs and its probe are in `notes/mitretopo2-join-evidence/`; what it was asked is `notes/mitretopo2-join-message.md`.

The four rows, by the engineer's report (its figures, not mine):

| Shape | Slope | Wall | Written volume (step) | Written area (step) | Raw volume | Raw area |
| --- | --- | --- | --- | --- | --- | --- |
| Single | 0.01 | 0.05 | 2350 (10) | 93950 (1) | 2347.9981231483785 | 93949.92527567034 |
| Single | 0.05 | 0.05 | 2300 (100) | 93387 (1) | 2333.94786912847 | 93387.9235035039 |
| Draft | 0.25 | 0.05 | 2000 (100) | 81080 (10) | 2026.3455803344186 | 81084.74461754897 |
| Draft | 0.25 | 1 | 39800 (100) | 80360 (10) | 39875.11362124759 | 80367.93787920085 |

Your own report has the third at 2026.3455803 and 81084.7446175 by your frustum-and-flush hand.

## Where things are

- The trial: the worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`, detached at `00765221`. Build and run here. Commit nothing, switch no branch.
- The base: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, detached at `125aaa39`, the batch without `mitretopo2`. Commit nothing there either.
- Your folder as before, `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz/`, with the new files in its `notes/` and `DECISIONS.md` there as it stands now.
- The worktrees of your first read are in other hands now: do not use them.

## Asked, in this order. An hour.

1. **The diff.** `git diff $(git merge-tree --write-tree 125aaa39 bc23d1ec) 00765221` in the trial: that it is the one test file, and what each changed line does. No file of the engine, no other test.
2. **The four rows, by your own arithmetic.** Volume and area of each from its dimensions, by a program of your own that reads no file of the branch's tests (`cases.rs` and `document.rs` may be read for the dimensions, `planes.rs` not until your own figures stand). Against them: the raw figures the trial builds, and what it writes at what step. The second row's written area is 0.92 of its step from the raw figure, and the fourth's 0.79: say what the shown reading is on each and why it stands there, and whether every written figure is within its step by the project's rule (a miss is more than one step).
3. **The base, on the same four rows:** refused in law M's sentence, as the batch pins them.
4. **The pins.** `expected` names four rows and no other: list every row of the test's two tables that the trial builds from triangles, and every row whose route differs between the base and the trial. The new assertion holds a triangle row's integrals to 1e-6 of `planes::figures`: is that hand independent of the engine, and does the test still pin the route of every row?
5. **The take-out** (N-103), yours: the call of `seam::flush` in `crates/engine/src/shell/mitres/layers.rs` out, and `shell_flush` is red on the four rows and on no other; restored (`git checkout -- crates/engine/src`), green. One panic line.
6. **One step to the side.** Twelve rows of your own beside the four (other slopes between 0.005 and 0.5, walls from 0.05 to 2, the Draft at other slopes): route, written figures and steps against your hand, on the trial and on the base. A row built outside its step, or an exact row at a wrong figure, is a finding; a row the base builds right and the trial refuses is a finding.
7. **No test dropped** (N-069): the names of the tests in the model's and the engine's test folders on the trial include every name on `125aaa39` and every name on `bc23d1ec`.
8. **Runs on the trial,** in the foreground, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`: the model's `shell_flush`, `shell_mitres`, `topo_sections`, `topo_far`; the engine's `--lib shell::`. The whole crates and the app's tests are on the node on this tree: not asked of you, and no window is needed.

## Rules that must not be broken

As in your first read: no commit, no branch switched, no edit left in a worktree at the end (`git status --short` empty in both); nothing under `vendor/`; never edit under `/Users/edwardtan/git/mp` or `/Users/edwardtan/git/solid`; no installs, no web request; `patch` is an alias that fetches from the network (use `git apply`), and short words are aliases (use `/usr/bin/grep`, `/bin/cp`, `/bin/rm`). The application is not started in this read (the binary has no `--help`: started bare or with an unknown flag it opens a real window on the owner's screen). Every loop of a probe has a bound and every probe a CPU limit (N-688 e). A run of more than a minute is one you can stop. Temporary files go in your folder.

## The report

Your last message, whole: it is the only copy that is kept, and a report file that the harness refuses is not worked around. First line: "Clean" or "Not clean" (clean: no loss of work, no wrong part or number). Then items 1 to 8 in their order; the four rows as a table with your hand, the raw figures and the written ones; every run with its start from `date`, exit, counts and seconds; the probes you did not run and why; `git status --short` of both worktrees; and that nothing of yours is still running.
