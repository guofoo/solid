# Review ED: the second read of `loftmatch1`, round 9 (`1d54432c`). To a fresh reviewer of another kind than its engineer, 2026-12-23 (decisions N-759, N-748, N-728, N-753, N-101, N-103)

Two and a half hours. You wrote none of this. The engineer is a Claude agent; you are not.

## What it is

`loftmatch1` joins the straight outlines of a Loft corner to corner. A Loft joined that way is a body of flat faces, and its Shell is asked in the order direct, stack, cutter (law M). Review DF (`review-df-loftmatch1-report.md` in your notes, with its probes and tables in the reviewer's folder, which you may read) found that behind a decline of the cutter the branch's own arm (a measured erosion accepted by `walls_hold`) wrote 22 of 22 notched Lofts outside their doubt and two outside their written step. Ruled before that (N-728 c 3) and again (N-748): the arm goes, and a decline goes to the sampled route.

Round 9 (`loftmatch1-round9-report-opus.md`, tables in `loftmatch1-round9-evidence/`):

- `27e780de`: the arm is removed. Behind a decline on a Loft joined anew, one opening is sampled; more than one is refused with "This loft's multi-opening shell needs the exact kernel." A new test file, `crates/model/tests/loft_declines.rs`, 58 rows.
- `c1be4ab0`, `61fab4b8`: `main` and the batch `ready22z` merged, with one hunk by hand in `mesh_engine.rs` and one line in `shell/direct/mod.rs`.
- `56a27264`, `1d54432c`: a follow-up in law R's code. `rails::flat_beside` is added and `straight_tool` in `crates/engine/src/finish.rs` requires it, so that a Loft side turned 1e-5° is still finished; and 36 rows of `crates/model/tests/chamfer_runs.rs` move from "fails as on `main`" to built.

The engineer did not run the app's `mass_properties::`, `export::` or the guard filters: two other runs of the app's tests held the machine.

Your trial is the head with the five test files of another branch (`flareapp1`) that the batch in front of it needs: the code under `crates/` and `app/src` outside those five files is `1d54432c`'s. Your base is that batch without the branch.

## Asked

1. **First runs, on the trial, in this order:** the app's `mass_properties::`; `export::`; the filters of `notes/app-source-guards.txt`; `finish::` whole. A red test is named in the first lines of your report, and the review goes on. The app's whole `refresh::` is left to another machine's run (it takes over an hour here).

2. **The arm is out.** Read `27e780de`. Replay review DF's matrix of 25 and its part 4C (`probe_4d_ruling3.rs` in the reviewer's folder) on the trial: for each row the route, the written figure, its step, the hand figure, the share of a step and the times of its doubt. No row takes the arm. Compare with the engineer's `r9_rows_table.tsv`.

3. **The fourteen rows over their raw doubt** (the report lists them; the test names them `SHORT_DOUBT`). The same fourteen on the base: times doubt and share of a step there. Then look beside them for a row outside its written step: notch angles of 6°, 7°, 9°, 11° and 13° by walls of 0.75, 1.25, 1.75, 2.25 and 3 mm, and the step at the middle section 0.5 and 2 mm instead of 1 at five of those. A row outside its written step is a finding. Rows over their raw doubt and inside their step are counted, trial and base.

4. **The row refused where the base builds it** (`arm_u2_narrow_3.2`). On the base and on the trial: what is built or said, against your hand figure. Then walls of 3.0, 3.1, 3.3 and 3.4 mm and the same part mirrored. A row the base builds within its step and the trial refuses is a finding.

5. **More than one opening.** The four rows the engineer names are refused on the base too. Try eight Lofts joined anew, open at both ends, that the base may build (a square to a smaller square turned 10° and 30°, a rectangle to a square, three sections; walls 0.5 to 2 mm): base against trial. Is the new sentence true of the part a person has?

6. **The follow-up in law R's code.**
   - Read `56a27264` and `1d54432c`.
   - On the trial: `finish::reach_table`, `refresh::tests::bar_answers::support` and the model's `chamfer_branch` (the other branch's tests of a refusal at a tangent branch): green.
   - `chamfer_flare` on the trial: its counts as on the base (exact, triangle, refused).
   - The 36 moved rows of `chamfer_runs` (`chamfer_runs_moved_rows.tsv`: the built volume is off the truth by 0.03% to 7.4% of what the Chamfer removes). For six of them, the worst among them, a hand figure of your own: is the written figure within its step and the raw figure within its doubt? Look at the body at the ends of the cut, where the 7.4% row is: is it a Chamfer of that edge?
   - With `flat_beside`'s condition taken out of `straight_tool`: which tests are red, at which lines. Restored, green.

7. **The take-outs again**, each alone: the arm put back (`shell.rs` from `1bef9ff2`), and the stack's bound taken out. The red lines with their messages; restored, green.

## Runs

Release, offline, four threads, in the foreground. On the trial, besides item 1: the model's `loft_declines`, `loft_shells`, `loftcopies`, `chamfer_runs`, `chamfer_flare`, `chamfer_branch`, `shell_mitres`, `shell_flush`; the engine's `loft_joining` and `loft_saved_finishes`.

## The verdict

First line "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. Then the items in order, each table as a file in your folder and named, every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds, and every probe you did not run.

If the time runs short, cut item 5 first, then the six hand figures of item 6 to three, and say so.
