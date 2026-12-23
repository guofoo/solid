# `loftmatch1`, round 9: ruling 3 turns (the arm goes), the stack's bound is held by a document, and the join with what is in front. To the same engineer (Opus), 2026-12-23 (decisions N-728, N-740, N-748, N-101, N-103, N-029, N-679, N-069)

Review DF of your head `1bef9ff2` is **not clean**: one finding against the branch, one against my changelog, and three things of the base's listed apart. Its report is `notes/review-df-loftmatch1-report.md`; its probes and tables are in `notes/review-df-loftmatch1-evidence/` and, whole, in the reviewer's folder (read only), which the header above names.

## The finding

Behind a decline of the cutter, on flat-faced Lofts of three sections with a V-notch, joined anew, the arm (`wall_layers` accepted by `walls_hold`, the route the reviewer calls `arm_held`) writes volumes outside its doubt, and twice outside its written step:

- A 60 mm square with a 10° notch, two walls stepping in by 1 mm at the middle section, a 2 mm wall, the top open: 23318.927 mm³ by the planes; the trial writes "about 22000 mm3" at a step of 1000 (22230.823 ± 447.307). The base writes "about 20000 mm3" at a step of 10000, which holds.
- The same with an 8° notch: 23693.688 by the planes; the trial writes "about 22000 mm3" (22288.336 ± 388.715).
- In the reviewer's matrix of 25 (five angles by five walls, `probe_4d_ruling3.rs`), 22 rows take the arm and all 22 are outside their doubt, by 1.001 to 4.065 times; one more in its part 4C.

Its reading of the cause: `wall_layers`' polar dual clips the notch's mitre where the planes run on to a sharp edge; `walls_hold` accepts the body; the cavity's budget charges the unmatched facet its area times the wall, without the notch's angle.

## Ruled (N-748)

N-728 (c) 3 said it beforehand: one row that does not hold, and the decline goes straight to the sampled route for all of them, and no threshold is moved to make a row hold.

1. **Behind a decline of the cutter on a Loft joined anew stands the sampled route, and nothing else.** The arm is out of that order. What your branch added for the arm, and nothing else then calls, is removed and not left dead. The entry of the arm for a test (N-740 c 2) is no longer owed.
2. **Not asked:** a repair of `wall_layers` at a notch, a new budget, a new construction.
3. **The sampled route's figure on these Lofts is then the branch's, and it must hold its written step** on every row of the reviewer's matrix and of your own sweep. The reviewer saw the sampled route's raw doubt exceeded on two rows (1.28 and 1.45 times) with the written step held, and the base does the same on its 8° rows: list what you see; change no threshold.
4. **The two rows the trial refuses and the base builds** (`arm_t3_lean_top_1.5`, `arm_l2_narrow_3.5`, the review's item 4): what each does after the change. For the second the reviewer finds the refusal true (the leg fills at that wall): say what the sampled route then writes, and whether it is right.
5. **The cost.** The reviewer measured `loft_shells` at 772 s with the cutter out, the large thin Shells going to the sampled route. With the cutter in and the arm out: the CPU of `loft_shells` and of the twenty Shells of the review's item 11, on your head before and after. A row that takes more than 60 s of CPU is listed.

## Tests (N-029, N-103)

- **The reviewer's rows stay as a test of the model:** the 25 of its matrix, its 4C row and the 30 arm rows of its part 4B. Each row is within its doubt and its written step of the figure by the planes, computed in the test from the dimensions and not copied, or it is refused in a sentence that is true.
- **Take-out:** the arm put back, and that test is red on the 22 rows. One panic line. Restored, green.
- **The stack's bound.** The reviewer found documents that reach it: `F1_n3_l10_k1e4_*` at 1.372 times the bound, and `steep_k1e6_0.05`, where the stack would hand back a closed body missing nine tenths of its volume and the bound refuses it. So the line asked by N-740 (c) 3, that law 1 keeps a document from reaching the bound, is untrue: correct it, and make `steep` the test that holds the bound (take-out: the bound out, red).
- The thresholds the review lists without a reason where they stand (`64` pieces a side in `sections.rs`; `N = 6`, the depths, `1e-7 * whole`, `1e-9` in `stack.rs`, `1e-5 * size` in `loft_before.rs`) get one line each, or are listed as not known.

## The join, last

When the items above are green on your head: `git merge main` as `main` then stands. By then the batch `ready22z` (`shellflush2`, `chamferflare2`) should be in, and perhaps `mitretopo2` with it. If `main` has not moved in code when you get there (`git log --oneline -3 main`), merge the branch `ready22z` instead and say so. Against `ready22z` git reports two conflicts today:

- `crates/engine/src/mesh_engine.rs`, in the lowering of a Chamfer or Fillet at the call of `blend_checked`. The other side (`chamferflare2`) walks from `source` down through placements to see whether a placed Fillet had joined the straight pick to a round (`picks.extended_round`), passes the answer as a new last argument `joined_round`, and records `cut.extended` after the call. Yours computes `carried_picks` and passes `&edges`. Both stand: the walk, your carried picks, one call with both, then the record.
- `crates/engine/src/shell/direct/mod.rs`: the other side adds `pub(crate) use convex::bevel_tool;`, yours `pub(super) mod stack;`. Both lines.

After the join, on the joined head: the tests both sides touched (the engine's `loft_joining` and `loft_saved_finishes`; the model's `loft_shells`, your new test, `chamfer_flare`, `chamfer_runs`, `chamferend`, `shell_flush`, `shell_mitres`, and `topo_sections` if `mitretopo2` is in); the engine's whole crate; the app's `mass_properties::`, `export::` and the filters of `notes/app-source-guards.txt`, with the count of app runs read first. A pin of the other side that your change moves is shown at its figure by hand before it is moved (N-679). No test of either side is dropped or weakened (N-069).

## Not yours

The changelog's two stale passages (the review's finding 2) are mine at the merge: give me the sentences as they should read on your joined head, with the figures. The base's three things listed apart are queued elsewhere.

Three hours. What the time does not reach is listed as not run.

## The report

Your last message, whole: it is the only copy that is kept. First line: what stands behind a decline now, and whether any row of the reviewer's matrix is outside its written step. Then items 1 to 5; the tests and take-outs with their panic lines; the join, hunk by hunk, with every file the merge commit changes beyond git's own join; every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the files changed over your last head, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/`; the head; `git status --short`; and that nothing of yours is still running.
