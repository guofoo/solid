# Review BG notes
14:37 start. Build of reviewP started (bg).
Item 1: vendor/csg_constrain/src/constrain.rs and drag.rs byte-identical to mp-v0.34.2 copy and to git show 15cf31c3a (sha f579a094..., 08e1c195...). region.rs identical between old and new platform. lib.rs: doc line + `use makepad_csg_cad::region; mod constrain; pub use constrain::*`. Only crates/engine depends on solid-sketch-solver; only sketch/solver.rs and solver_work.rs import it; no other `constrain::` use in crates/app/ or in makepad libs outside csg_cad/src/constrain.
14:40 v015 rebuilt (app only, 11 s). 14:41 app whole crate started (bg) in reviewP.
Item 5: facade refusals = Fillet mode!=Round or tension Some; BevelVertex; Loft section with frame; Seg::Cubic in profile; EdgeFilter seam=true; Role::Operand described. Engine builds Round/None, frame None, EdgeFilter{near,..Default} (seam false); never Cubic/BevelVertex. Unreachable from our documents (by reading). Explicit match lists replace wildcards with the same mapping (exhaustive).
Item 6: changelog paragraph vs third-run CSV: 8 cells differ; 7 one step coarser + cone 0.3 x0.1 unavailable. Matches.
Item 2: drive.py/compare.py; batch of 54 docs (47 by-hand, 4 samples, 3 own) on both builds running.
Item 3: plate at 1320/1000/760: 292-1178 px differ, all in toolbar icon antialiasing (y<120); visually same in x3 crop.
Put-back A: copy .worktrees/new/reviewBG-copy; engine needs Report adaptation (engineer's reversal-report.diff, applied with /usr/bin/patch; git apply in subdir ignored it silently, main checkout verified untouched).
14:51 Put-back A (engine -> makepad_csg_cad::constrain + engineer's Report adaptation): solver_bits FAILS on content ("typed" coords differ, e.g. pt 26/27 bits); follows_as_tag FAILS 3 of 9 rows (B6 released file byte 1222; Box 30.000000001 released byte 881; Slot dia 24: Sketch 2 failed "part references conflict with Length 1 = 10 mm"); builds_as_tag PASSES and read_as_tag PASSES with platform solver (they do not hold the pin).
14:53-14:55 Put-back B (cone 0.3 x0.1 off KEPT_FAULTS): engine facet_table FAILS ("rounded volume 0, check KEPT_FAULTS"); app mass_properties test FAILS ("about 2 x 2 x 2 mm, volume unavailable").
Own parts via sketch edit (SK mode): own1 Length 4 -> 2.75 + Release Reference of "Point on: Point 3, Line 1" (Released the relation to the part.); own2 Sketch 2 Length 1 -> 9.5 (Tangent not releasable: "Pick a referenced curve..."); own3 Length 1 -> 13 (Point on not releasable). All trees same, saved bytes same (3103, 5704, 3335).
Pictures plate/long/own1 x 3 widths x 3 states: only toolbar icon pixels differ (y<120), 292-1196 px; below y=120 at most 1 pixel. Horizontal/Vertical sketch icons: port draws symmetric end caps, main asymmetric.
15:15 Runs: engine 462 passed 0 failed (401 s); model builds/follows/read_as_tag, finish_ties(6), refgone(32, 369 s), refsay: 42 passed (400 s); every_tracked_part_round_trips 1 passed (14 s); guards 34 passed (163 s). Copy removed 15:17.
c1 (failed chamfer) pictures: same pattern as plate.
15:40 Item 2 done: 54 docs (47 by-hand, 4 samples, 3 own) + 5 sketch-edit runs = 59 comparisons, 454 row reads + 448 after-edit reads (622 exact volume lines, 24 'about' lines in handle-and-funnel), all trees identical ids stripped incl. coordinates; 53 saves byte-identical; w, tag-w, now-w-a, now-w-after-60 no edit (sketch alone, no dimension). compare-all.txt.
Volumes: 39 as recorded (296 s). Demos started 15:2x.
15:55 demos 34 passed (1677 s)
17:35 App whole crate: 1351 passed, 2 ignored, 0 failed (10,494 s) + 7 in other binaries; exit 0. Both worktrees clean; copy removed; nothing running.
