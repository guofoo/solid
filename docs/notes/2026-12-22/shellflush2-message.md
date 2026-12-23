# `shellflush2`: the mitred inward offset closes its loops before the merge welds them (trial K, in the kernel). The message to the same Codex engineer, 2026-12-22 (decisions N-706, N-717, N-085, N-101, N-103, N-109)

Stage 1 is read (`report.md`). It answers what was asked and goes further than the brief knew to ask: the fault is not the flush boss but any four-face corner of the moved faces where the neighbours change (one slope and a step are enough), it is in the kernel before any figure is integrated (`mate_edges` writes one intersection over another, the merge keeps one vertex where two and a short edge are needed), and the Shell's own checks pass it because each curve has the right ends by itself. On your reduction 34 of 46 exact builds miss, by up to 22,583 steps of the volume. That was not known.

## Ruled: K. Not F now. No D.

- **K is the repair where the fault is** (decision N-109): the loops are closed before the merge. Under K every exact build of your two sets is within its step with every seam end in place (47 and 18), nothing is written wrong, the kernel's 2,590 tests and the facade's 94 pass, and the 109 tracked Shells and the 39 volumes are the same to the last bit.
- **F is a net and its fall-back writes wrong figures.** It catches all 48 misses on the base, where K leaves none to catch; and where it fires, the Shell goes to triangles, which wrote six wrong results. It is not added now. It is queued for after the triangle route refuses what it cannot verify (another branch, `mitrefall2`, in review).
- **No D:** agreed. A vertex's residual bounds neither a missing edge nor what the integral loses.

## Asked

1. **K as the kernel makes its repairs.** The kernel's repairs that are not upstream are fields of `UpstreamFixes` (`vendor/csg_brep/src/kernel.rs`), off by default, each with its record, and the facade turns all of them on (`UpstreamFixes::all()` in `ops.rs`). Look at how the last ones for the offset were added (`offset_extended_edges_mated`, `offset_excess_faces_after_merge`) and do the same: the field, its record, the condition in `do_extended_offset`, and what `all()` needs to take it. The kernel's whole suite then passes as it is with the field off, and your test of K turns it on. The kernel's change in commits of its own; anything the facade needs in a commit of its own.
2. **Its reach.** K's condition is an inward solid offset with extended convex edges. In this workspace that is asked in one place (the facade's Shell, `ops.rs`, with the mitre on); say so by your own search, and what else in the kernel can reach the condition.
3. **The regression, in two places.** In the kernel's tests: your nine-face stock with both triples present, the kernel's integral and the triangles' integral both at the hand figure (2500.657897), and every inner face's area by hand (your `pin.rs` and `small-faces.tsv`). In the model's tests: a table generated from your lists (the reduction and the related set), the plane integrals computed in the test, every written volume and area within its step, every expected seam end at a vertex, and the counts asserted as figures (47, 0, 1, 0, 0, 2 and 18, 0, 1, 0, 0, 1) so that a row that changes its end is red.
4. **What K leaves open,** by name, with what each writes and that it is right: the slope of 0.01 that falls back, the slope of 0.05 that is refused (its words), the whole Draft, and trims that are curved. A row that still writes a wrong figure under K is said first in the report.
5. **Take-out.** The field off: which rows of the two tests are red, one panic line each; on again, green.
6. **Nothing else moves.** The tracked Shells as in your `K-tracked.tsv` (109 exact, three from triangles, 106 refusals), every field the same. `tools/gate/volumes.sh`. The engine's whole crate; the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`.
7. **Two branches that are not on `main` and meet this one.** Do not merge either. `mitrefall2` holds six of your rows by name as they are today, wrong, so that they are seen when they change (`loft_flush_0.05`, `loft_flush_3.95`, `wedge_flush_0.05`, each on two entries, in the model's `shell_mitres`): give the figure each writes under K, so that the rows can be set when the two meet. `shellcorner2` asks the mitred offset first on parts that have a curved face and a flat inside corner: by the kernel's offset called with the mitre on, as you called it, ten such parts with a step at a slope (a through Hole beside it), on the base and under K, against the plane integrals.
8. **For the changelog,** two sentences a person can check: the smallest part in figures (what it read and what it reads), and what is still refused or built from triangles.

## Where you work

Your worktree is the same folder, on a new branch, `shellflush2`, cut at today's `main` (`8931f031`), clean. Since your trials' base `main` has taken four files of the app (the Properties panel) and nothing else. Your trial commits stay on `shellflush1` as the record; take K from there by hand.

The architect reads every commit under `vendor/` line by line before it goes anywhere, has the kernel's tests run on another machine and compares the table of volumes.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. The kernel's whole suite in the copy you made for it; the facade's whole crate; the engine's whole crate; the model's new binary and the four named in item 6; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound, and a probe has a CPU limit.

No app, no window, no demo: your sandbox cannot count the runs of the app's tests on the machine. The app's `mass_properties::` and `export::` are run on your head when you hand back, before a review is spent on it.

`patch` is an alias that fetches from the network in this shell: use `git apply`.

Two hours. At the box's end hand back what is built and proved, with what is left listed.

## The report

`report2.md` in your folder, and your last message the same text. First, in a paragraph: K as built, how the facade comes to have it on, and the counts on `main` and on your head. Then items 1 to 8 with their tables beside the report, the take-out with its panic lines, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 8931f031..HEAD` with the commits under `vendor/csg_brep` and under `vendor/csg_brep_model` named apart, `git status --short`, and that nothing of yours is still running.
