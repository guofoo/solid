# `shellcover1`, stage 2, the go-on: the batch on the node merged in, and the table of far Shells moved by the rule (message to the same engineer), 2026-12-22 (decisions N-676, N-690, N-691, N-693)

Stage 2 is read (`report2.md`). Both laws do what was ruled: all 50 far failures open, the 25 recoverable refusals build, the 404 clear controls stay clear, 141 refusals in words, no figure outside its doubt, the three take-outs. Two things are left before it can be reviewed: your branch stands on a tree that is behind, and `shell_far` is red on it.

One remark. You amended a commit of your own and said so. Nothing was lost, since nobody had the earlier one. The rule stands all the same: a correction is a new commit.

## 1. Merge `ready22f` (`f2009a8f`)

It is the next batch, in its whole run on another machine now, and it goes onto `main` when that is green. It holds:

- `main` as it is today: the batch you merged (`31465347`) went in unchanged, with one repair on top, in `crates/engine/tests/shell_far.rs` alone (round 11). The table has a new form there: `Want::AtSize(&'static str)` for a Chamfer the chain cuts at its size in triangles, the constants `NOT_TAKEN` and `CUT_AT_SIZE` around the reason, `reason_of`, and an `AtSize` row holds `shown_volume(0.)` and `shown_area(0.)` within their error of the hand figure (3314.982918 mm³, 3462.309258 mm²). `Chamfer2` at 1e6 is `AtSize(NOT_VERIFIED)` and `Chamfer2V` at 1e6 is `AtSize(TRIANGLE_CHECK)`.
- `focusheld1`: the app alone.
- Stage 4 of `exactdoubt1` with `centretiny1`: an exact body's volume carries `4ε × reach × area` more doubt, so its step is coarser far out; a centre coordinate smaller than its doubt is written as 0. Product files `crates/engine/src/digits.rs`, `finish_spread.rs`, `shell/direct/mod.rs`; tests in `crossing_bores.rs`, `shell_flat/places.rs` with `places/exact_volume.rs`, the model's `shell_documents/moves.rs`.
- `ribdraft1`, which you hold already.

Git finds one conflict, and it has substance: `crates/engine/src/shell/direct/mod.rs`.

- **The other side.** Stage 4 took the file's private `rounding(body)` away. `resolved` now computes `reach` itself and calls `crate::finish_spread::rounding(reach, bounds.size().length())`: one formula for the refusal's edge and for what the figures count.
- **Your side.** You made `rounding` `pub(super)` and read it for the planar fallback's limit.
- **Asked.** One formula. Your limit calls `finish_spread::rounding` as `resolved` does. Say where it is read and what the limit's figure is afterwards (your report says about 9 billion mm).

Stage 4 also meets your tables without a conflict: steps you recorded may be coarser under its law. Run your tables on the merged tree. A row that moves is moved by the rule (the step the law gives), counted and listed; no figure is taken from the output.

## 2. `shell_far`, by the rule

On the merged tree the table is round 11's. Your report names 12 of its 54 rows that your laws move: `Chamfer2` and `Chamfer2V` at 1e6, 1e7 and 3.5e7 (round 11 already holds the two at 1e6), and both at 5e7 and at ±1e8, which build now where the table expects a refusal.

For each row that is still red after the merge:

- the route before and after, and which law moves it;
- its `Want` moved to that route. A row that builds on triangles holds `shown_volume(0.)` and `shown_area(0.)` within their error of the hand figure, as the `AtSize` rows do. A row that is refused holds its sentence. No row is dropped;
- red with law 1 taken out: which rows, one panic line.

After it the engine's whole crate is green. There is no known red left.

## 3. Two questions

**`convex::build`'s fourth argument.** Before stage 2, `direct::build` passed `false` and `direct::reference` passed `true`. Now both pass a `&mut bool` that answers "covered". Say what the old flag did, where that difference between the two callers is now, and which test fails if `reference` behaves as `build` does. If nothing needs it, show why.

**Another branch's rows.** `shellnet1` (`02d16f37`, not merged; do not merge it) adds a test to the same file, `the_stored_bevel_net_keeps_the_far_posts_and_their_walls`: 22 posts sketched far out, each with the route it must take (`Exact`, `AtSize(UNPROVED)`, `AtSize(NOT_VERIFIED)`, `AtSize(NO_OFFSET)`), the wall and the hand figures. Read it with `git show 02d16f37:crates/engine/tests/shell_far.rs`, run that test on your merged head from a copy you do not commit, and say which of its rows your laws move and to what. Whichever branch merges second moves them.

## Runs

As in the stage 2 message: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. The engine's whole crate; the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. No app, no window, no demo.

## The report

`report3.md` in your folder, and your last message the same text. First, in a paragraph: what the merge moved and what is left. Then items 1 to 3, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline --first-parent 2135230e..HEAD`, `git status --short`, and that nothing of yours is still running.
