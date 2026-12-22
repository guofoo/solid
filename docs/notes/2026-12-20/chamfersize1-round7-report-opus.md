# chamfersize1 round 7: the engineer's report (fresh Opus engineer), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

chamfersize1 round 7: hand-back (fresh Opus engineer). Started 11:17:35, finished 14:13:20 (times from `date`, 2026-12-20). Worktree /Users/edwardtan/git/solid-new/.worktrees/new/agyC, branch chamfersize1. Head is e8f9239a. Nothing changed under vendor/.

## My own findings first

1. **The merge of main had broken one of the branch's own engine tests, and I repaired it.** The first engine crate run failed in `crates/engine/tests/chamfer_size.rs`, test `fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`, at line 1220: "R=1 S=1.5: The exact kernel reports that the 1.5 mm chamfer does not fit…".
   - The test is green at 69fe6dce and red at ae26602f, which is my round-7 merge of main, before any repair.
   - A probe (Box 20 with Fillet R and a Chamfer on the run, R = 1, 2, 3, 5 at the test's sizes) gives the same answer on main 1dd37cb9, ae26602f and head, for every row:
     - every Chamfer over R fails with "does not fit";
     - R=2 S=2 fails with "could not be closed as a solid body";
     - the rest are exact.
   - Before the merge, 69fe6dce showed those rows "about". Main's Law A1 (N-526) now shows a triangle finish only when it is a closed body the Chamfer changed.
   - Head therefore matches main exactly. I changed the test to accept either a refusal or an "about" body, carrying the same words (commit e8f9239a).
   - I corrected the changelog sentence that said a does-not-fit Chamfer is always shown "about".
2. **Two faults outside the class, both already present on main and recorded in the changelog's Still open bullet:**
   - (a) The triangle route's own Fillet on a leaning Loft wall ends in the plane x=8, so there is no run round its arc. On a Loft the kernel does not build (three sections), a side-edge Chamfer cuts the side edge and part of the arc and leaves the bottom edge sharp, and a pick on the arc is refused with "could not verify". Head and main give the same answer.
   - (b) A Chamfer that does not fit (size 3) is built "about", with some edges of the run left uncut, on both trees.

## The class

The class is 1749 generated rows. It covers:
- stocks: Loft (fb/fl), Lean, Taper, BoxLoft and a three-section Loft;
- Fillet on the bottom or the lateral edge, R = 2;
- picks: corner, arc or bottomX alone, each pair, and all three;
- sizes 1, 1.8 and 3;
- places: origin, away (1000, −700, 2500), and turned (−300, 150, 40) at 20/35/−15° with k = 0.37.

679 of these rows are the class proper: main builds them exact and the branch does not.

| Count | Before (ae26602f) | After (head) |
| --- | --- | --- |
| Built whole as on main | 0 | 0 |
| Built whole and now at Size where main was over Size | 175 (Taper) | 175 (Taper) |
| Built whole and now at Size where main was under Size | 36 | 504 (Loft, Lean) |
| Cut on fewer edges than main | 180 | 0 |
| Failed where main builds | 288 | 0 |

Outside the class proper:
- 443 rows fail on main and head the same way (the does-not-fit rows).
- 7 rows (Rev270 at 1.8) fail on main ("could not be closed") and build on head, "about" 6645.08±53.8.
- 426 rows are identical on both trees.
- 194 rows have another figure: constant-angle edges are now exact at Size, and Taper at 1.8 and Rev270 are "about" on both trees with different figures.

The table holding this is `crates/model/tests/chamfer_runs.rs`. It is generated from those lists, builds real documents and checks:
- every edge of the run is cut, sampled at placed coordinates;
- the removed volume is within 6% of a hand figure for the run cut at Size (1e-3·k³ for the exact square walls);
- the truth lies inside the shown figure ± its allowance;
- the reason's words.

It also holds the reviewer's four rows and a Hole after the Chamfer at three places. The hand figure is an independent Simpson sweep with end planes; it matches my Python integrator (23.720488).

Measurement logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/chamfersize1-r7/: class-main.log, class-head0.log (before) and class-head5.log (after). The four counts are tools/four.py's. The tables are table-class-before.tsv and table-class-after.tsv. Each row was written to the log before its build.

## Main's 10873.374203 against Size

On the reviewer's Loft (Fillet body 10895.396303), main removes 22.0221 mm³. That is the rolling-ball law (setback = Size/tan(α/2)); my ball-law hand figure is 22.0075.

At Size the run removes 23.720488 by hand, so the truth is 10871.675815. **Main is under Size by 1.713 mm³ (7.2% of the removal).** Its setback runs from 0.8405·Size on the bottom edge (99.926°) to 0.985·Size on the side edge (90.861°).

At 1.8 the hand figure removes 76.216004 against the ball law's 70.814636.

## Way chosen

**Way 1, a variant: the triangle route cuts the run on the kernel's own triangles of the stock.** When the kernel refuses with one of its three chamfer-size sentences, the engine rebuilds the triangle stand-in. Each Chamfer's stock is then the kernel's tessellation (`Exact::triangles`, chord 0.05), so the Fillet's real arc is there and the run round it is cut at Size.

The body is "about", with the kernel's sentence as the reason. The kernel's corner normals are given back after the Boolean, so that the display's facet estimate is not misled.

Costs of the other ways:
- **Way 2** needs a new equal-setback, variable-law chamfer solver in the kernel. Its constant-distance solver keeps a constant chord, not an equal setback, and the bevel crosses a curved Fillet. That is deep and risky, and more than a round.
- **Way 3** builds as main does (ball law) labelled "about". It would keep main's figures that are under and over Size.

## The repairs and their take-outs

Each take-out was run on chamfer_runs, then restored with git checkout and run green again: 6 passed, 5.32 s.

- **The exact-stock route.** In `crates/engine/src/mesh_engine.rs` (`exact_stock`, `exact_stock_preview`, `chamfer_size_refusal`, and the hooks in `build_named_with_budget`, `refine_with_budget`, `build_cancellable` and the Fillet/Chamfer arm of `lower`), and in `crates/engine/src/exact.rs` `Exact::triangles`.
  - Take-out: `if true { return Ok(None); }` in `exact_stock`. Run 12:10:38–12:10:47, exit 101.
  - Panic: "crates/model/tests/chamfer_runs.rs:379:5: 96 bad rows".
  - Bad rows: leaning 96, loft 102, reviewers 15. Example: "Lean.Bottom picks=lateral size=1 origin after=Nothing: arc keeps 250 of its 689 points: not cut along its length".
- **The kernel normals.** In `crates/engine/src/exact.rs` `with_kernel_normals`, and `crates/engine/src/display.rs` `smooth_corner_normals`.
  - Take-out: `if true { return; }`. Run 12:10:54–12:11:05, exit 101.
  - Bad rows: leaning 36, loft 48, tapered 24, reviewers 10. Example: "Lean.Bottom picks=lateral size=1 origin after=Nothing: removes 44.590473 where the run cut at Size removes 23.807197 (k^3 = 1)".
- **A later feature's normals given back** (`build_preview`, `picks.kernel_normals`).
  - Take-out: `if false && …`. Run 12:11:11–12:11:21, exit 101.
  - Panic: "chamfer_runs.rs:418:5: 6 bad rows". Example: "Loft.Bottom picks=arc size=1 origin after=Hole: removes 65.593923 where the run cut at Size removes 23.720488".

In `app/src/mass_properties/about.rs`:
- Round 6's `assert_bottom_plus_x_edge_uncut` is gone from the cells the kernel refuses. They now use `assert_run_cut`, which reads 101 points per piece over the whole run, at placed coordinates scaled by k. Their truth is `flat_pair_trio_whole_run_hand`.
- The cells built by the triangle route alone (`mesh_only`) keep the picked-edge-only figure. Their assertion is renamed `assert_triangle_route_leaves_bottom_plus_x_edge`, with a comment saying that main does the same.
- New test `whole_run_removal_matches_the_chamfer_runs_table`.

## The reviewer's four rows as they now build

Loft, Fillet on the bottom edge, Size 1, origin: arc alone, all three, bottom edge alone, and side edge alone. Each row:
- is built "about" with all three edges cut;
- shows 10871.666050 ± 24.600954 against 10871.675815 by hand;
- gives the reason "The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."

The app's Properties reads "about 10900 mm3" for Pair and "about 10100 mm3" for Trio, with every edge cut.

## The changelog as it now reads

The full text is in `git diff 69fe6dce -- CHANGELOG.md`.

- **Saved-part passage:** "…now opens as "about", with the reason in Properties. Where the exact kernel builds the body before the Chamfer, the Chamfer is cut in triangles on that body's own triangles: the pick runs on round the Fillet's arc as it did before this version, every edge the build before this version cut is cut, and each is cut at Size along each face (decision N-630). Where the faces meet at more than a right angle that removes more than the build before this version, which set back less than Size there, and where they meet at less it removes less. For example, a Loft from 16 × 8 mm to 30 × 15 mm over 40 mm with a 2 mm Fillet on its bottom +Z edge and a 1 mm Chamfer picked on its side edge, the Fillet's arc or its bottom +X edge was built exact at 10873.374 mm³ before this version and reads "about 10900 mm3" here, where the run cut at Size is 10871.676 mm³ by hand; with a 5 mm hole through it as well (m-rect-top-together…) it read "volume 10126.35 mm3" and reads "about 10100 mm3", where the run cut at Size is 10124.649 mm³."
  - The 10124.649 is main's exact Fillet+Hole body less 23.720488. Computing it from my ball-law hand figure instead gives 10124.634.
- **Still open bullet:** now says that where the kernel builds the stock, the whole run is cut at Size on its triangles wherever it was picked, and that the allowance is the whole removal. Does-not-fit and unsupported surfaces go to the triangle route alone, as on main: "about" where it closes and changes the body, otherwise the Chamfer fails with the kernel's sentence. It also states the three-section Loft limit.
- **Removed:** main's known problem "At an edge other than a right angle, an approximate Chamfer sets Size back… Tracked as `chamfersize1`". This branch resolves it.

## Runs

Every cargo command had CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4.

| Run | Time | Exit | Passed / failed / ignored | Seconds | ps count read before |
| --- | --- | --- | --- | --- | --- |
| Engine whole crate, first | 12:34:27–12:35:05 | 101 | chamfer_size 11 / 1 | — | — |
| Engine whole crate, after repair, `--no-fail-fast` | 12:37:49–12:43:44 | 0 | 524 / 0 / 0 in 52 binaries | 354.6 real | — |
| Model whole crate, `--no-fail-fast` | 12:55:01–14:13:07 | 0 | 975 / 0 / 4 in 110 binaries (chamfer_runs included) | 4685.7 real | — |
| App `mass_properties::about` | 12:13:35–about 12:23:40 | 0 | 20 / 0 / 0 | 564.5 | 0 |
| App `mass_properties::` plus the seven guards | 12:43:50–12:53:26 | 0 | 89 / 0 / 0 | 553.2 test, 570.3 real | 0 |
| `tools/gate/volumes.sh` | 12:53:32–12:54:52 | 0 | "39 bodies compared, 0 not compared, all as recorded" | 271.1 CPU | — |

- **Tracked parts with a Chamfer:** 235 tracked .solid files, 237 bodies, each built by one MeshEngine on main 1dd37cb9 (chamferM) and on head. Head 12:23:55–12:29:00, main 12:29:00–12:34:13, both exit 0. The sorted results are byte-identical: 181 exact and 56 failed on both, the failures being stale picks and seed-off fixtures. None that is exact and right becomes "about" or fails. Logs: parts-agyC.sorted and parts-chamferM.sorted in the scratch folder.
- **No raw figure moved** in volumes.txt, so the N-595 grep was not needed.

## Not run, and departures from the rules

- Facade and kernel tests: not run, because nothing under vendor/ changed (`git diff ae26602f..HEAD -- vendor` is empty).
- The whole app crate: not run, as the brief scoped it.
- No take-out for the about.rs and chamfer_size.rs changes: they are tests, not repairs.
- No hidden-window session of the app.
- Some runs were not in the foreground:
  - The first cargo build in chamferM, early in the round, I started in the background myself.
  - The first app about run and the parts probe were started in the foreground and moved to the background by the harness after 180 s.
  - The second app run, volumes.sh and the model crate I started in the background, knowing a foreground command would be moved anyway.
  - None of these overlapped another of my cargo runs.
- chamferM was detached at 69fe6dce and ae26602f for the bisection. It is back at 1dd37cb9 and clean. My scratch test files there were removed.

## Git

`git log --oneline 69fe6dce..HEAD` lists 98 commits; 94 of them come in through the merge of main. The branch's own commits (`--first-parent`):

- e8f9239a chamfersize1 round 7: the Fillet-run test takes main's refusal where the triangle finish is not a closed, changed body
- 0d9832fb chamfersize1 round 7: the about cells and the changelog say the whole run is cut at Size (N-630)
- 86798909 chamfersize1 round 7: a Chamfer the kernel refuses at Size is cut on the kernel's triangles (N-630)
- ae26602f Merge branch 'main' into chamfersize1

`git status --short` in agyC is empty, and in chamferM it is empty.
