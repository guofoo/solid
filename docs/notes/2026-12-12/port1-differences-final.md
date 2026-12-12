# port1: differences on makepad 57c69fb07 / relax 044548143 (head 2528fb2a)

Old platform: makepad 15cf31c3a, relax dec2c5b01 (release check of v0.34.2, all green).
Nothing below was accepted: no record, expectation or test was changed. Each row waits for a ruling.

Platform cause, unless said otherwise: commit f748b1293 ("Render and modelling", 2026-12-06), the only
commit of 15cf31c3a..57c69fb07 that touches libs/csg/csg_cad/src/constrain*.rs. Its hunk that moves a
solve: `iterate_weighted` (old constrain.rs 630-690, new 940-1015) now
(a) calls the new `pin_fixed` (new 905-935) first: every unknown held by exactly one driving
    Fix/FixX/FixY is set to its target and held (inverse weight 0), so the rows on it see a constant;
(b) splits the rows into independent components (`sparse::split_components`, new sparse.rs) and drops
    the components with no free unknown, then solves J W^-1 J^T per component by a sparse shifted
    Cholesky (`form_normal_matrix`, `solve_spd_shifted`) instead of one dense Cholesky over all rows.
The loop's stop (`max_abs(r) > tol`, accept on lower cost, lambda schedule) is as before. So a solve
that converges lands on a pose that differs in the last digits; a solve that stalls stalls elsewhere,
and a fixed point no longer moves at all.

## Solver first (SOLID_SKETCH_COMPARE=1 cargo test -p solid-model: 822 passed, 6 failed, 4 ignored; old 828/0)

| # | Test | Expects | Gets | Cause | Judgement |
|---|------|---------|------|-------|-----------|
| 1 | model fully_fixed_edits::fully_fixed_edits_match_review_j_baseline | knob-v1.solid sketch 1, typing 12+ on a dimension is refused naming the relations of review J's baseline | the same refusal also names "Coincident: Point 1, Origin." | (a): the origin's Fix now pins the origin, so the stalled solve leaves its residual on the origin coincidence, which `report.failing` then names | Another answer, arguably as good: the edit is still refused and nothing moves; the designer reads one more relation in the list of those that cannot all hold. The test stops at its first differing row; the other rows were not listed (probe written, not run). |
| 2 | model one_pose::what_the_relations_make_one_is_stored_as_one_and_moved_less_than_the_tolerance | equalities left as two numbers once opened: typed arc size (62,10), vertical (312,21) | (62,14), (312,30): the counts as stored, i.e. opening no longer makes these 4 arc sizes and 9 verticals one number | (b) most likely: the settle's solve now ends inside the tolerance without the step that used to land both ends on one bit-identical coordinate. Not confirmed per sketch. | Worse by the test's own rule (ruling 1 of one_pose): sizes and positions differ by under the tolerance (largest stored move still < 1e-6, asserted after), so a designer sees nothing on screen, but a vertical's two ends are stored as two numbers again. |
| 3 | model opens_as_main::every_saved_file_main_opens_opens_the_same_here | 537 files open to main's recorded pose and resave to the same bytes | 218 record lines differ: 49 files no longer resave to the same bytes; 60 point/radius lines in 11 files move 1e-9 to 1.06e-7 | (a)+(b) | Mostly as good or better: the moved values land on the exact figure (cleaned-designer point 7: 80.62500000615536 -> 80.625; lever-built point 3: 80.00000000002393 -> 80.0). One file not toward a round figure: review-t-work/coarcs/near-support.solid moves 1.06e-7 (radius 1 2: 9.999982928975907 -> 9.999982973513442). Not visible to a designer. |
| 4 | model opens_as_main::sketches_authored_through_the_commands_answer_and_solve_as_on_main (ZeroLine cells, 6 of 288) | Coincident of a line's own two ends is refused: "Line 2 needs two different endpoints." | Accepted (Ok): the ends are left about 8e-10 apart, so the engine's own check (`check_endpoints`, crates/engine/src/sketch/solver.rs:557-562, which allows 8 eps times the motion) does not see them as one; freedom 7->5 / 8->6; the next Fix is refused as redundant; points move by mm (5.000000000000001 8.660254037844386 -> -2.588190453883462 9.65925826555576) | (b): the solve now stops at residual tol with the ends a hair apart instead of bit-equal | Wrong: a zero-length line is accepted and kept in the sketch, and the sketch's other relations then refuse. A designer sees a line collapse to a point and the sketch go wrong instead of a refusal. |
| 5 | same test, LineCircle PointOn tangent (2 cells) | point 1 1 at 0.030927362246352307 -0.019233038707903466 | moved about 4.9e-7 | (b) | As good: an under-held point solved to a nearby valid place; not visible. |
| 6 | model sketch_file_roundtrip::every_tracked_part_round_trips | every tracked file opens; the sketches that keep their first pose are KEPT_FIRST_POSE (21) | docs/notes/2026-12-07/review-z6-parts/f1c-parallel-side-before-first-corner-moved.solid no longer opens ("This Solid document is damaged: item 1 Outline 1: A path needs at least three different corners."); and channel.solid, channel-v1.solid, channel-changed.solid item 3 now reach the floor (18 kept, not 21) | (b) for both; the f1c file: its 4 corners have three nearly on x = -69.333 with two overlapping verticals; the new solve collapses two corners onto one point exactly (not traced line by line) | f1c: wrong. A file that opened on the old platform now refuses as damaged: loss of access to work. The channels: better (they now settle to the floor, which the old solver could not reach). |
| 7 | model sketch_file_roundtrip::the_channel_keeps_the_first_saved_pose_of_its_row | channel.solid item 3 point 1 keeps main's first pose [-9.00000007752565, -116.94999999999655] | [-9.000000000000007, -116.95] | (b), the same as row 6's channels | Better: the point lands on the drawn figure (-9, -116.95); moves 7.8e-8, not visible. |

## Elsewhere (cargo test --release --offline --no-fail-fast, still running when written)

| # | Test | Expects | Gets | Cause | Judgement |
|---|------|---------|------|-------|-----------|
| 8 | app mass_properties::the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit | every body of facet_cases written true to its last digit | FAILED (detail below when the test's output is in) | not yet read; libs/csg/csg_mesh changed (bvh.rs, validate.rs, stl.rs) and csg_sdf/shape.rs | not yet judged |

Demos 34/34 and volumes 39/39 as recorded on the new platform: no built body's volume changed.

---------------------------------------------------------------------------------------------------
## Update 23:40: the full suite has ended

`cargo test --release --offline --no-fail-fast` on 2528fb2a (makepad 57c69fb07, relax 044548143),
16:53 to 23:28: **2487 passed, 13 failed, 8 ignored** (old platform: 2500 passed, 0 failed, 8 ignored).
Nothing was left running. Of the 13 failures, 6 are rows 1 to 7 above (fully_fixed_edits, one_pose,
opens_as_main x2, sketch_file_roundtrip x2). The other 7 are new rows:

| # | Test | Expects | Gets | Cause | Judgement |
|---|------|---------|------|-------|-----------|
| 8 | app mass_properties::the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit | a body of triangles is written no more than two places coarser than it bears | "a cone shelled 1, x1: writes to 100 where it bears 4.5e-2"; "a cone shelled 2, x1: writes to 1000 where it bears 2.9e-1". The digits written are still true (900 for 861.0168; 1000 for 1446.2738) | the volume's error bound has grown: the engine's facet_table run on the new platform gives value 860.9722 +- 33.0214 (cone shelled 1) and 1445.9808 +- 159.8869 (cone shelled 2). The mesh of the shelled cone changed: f748b1293 is the only commit touching libs/csg (csg_graph lib.rs/edges.rs, csg_mesh bvh/validate, csg_sdf). The old platform's figures are being run now (facet_table on 15cf31c3a); the platform lines owed | not yet judged. Truth holds (the digits are right); the bound got 3 places coarser |
| 9 | engine facet_table::every_hollow_body_of_triangles_is_written_to_digits_its_bound_holds | the same rule on the engine's table | the same two cells: written to 100 where the body bears 0.0446, and to 1000 where it bears 0.2929 | as row 8 | as row 8 |
| 10 | engine sketch::solver::round_sizes::tests::exact_round_inspection_agrees_with_qr_for_free_and_duplicate_radii | our exact inspection's report == the platform's report | equal in every field that existed before; ours has conflicts, point_freedoms, circle_freedoms and driven_values empty, while the platform fills them (conflicts [Redundant {0,1}], a freedom for each point and circle) | the port's own `exact_report` (2528fb2a), against f748b1293's new Report fields filled in report_from | **This is the "two kinds of report" you asked about, shown by a test that already existed.** Our exact paths and the platform's path give two kinds of report. Repair proposed (engine, my port's own code): the exact paths fill the four fields from their own structure, the way the platform does. Or rule otherwise |
| 11 | engine sketch::solver::round_sizes::tests::equal_radii_use_full_sketch_damping_and_leave_unrelated_points_still | try_size's pose == the general solve with every point held by a Fix | radii 5.999999999962715 / 5.99999999993977 against the held solve's 5.999999995999961 / 5.99999999399994 (4e-9 apart; both within tolerance of 6) | f748b1293 pin_fixed + the component split: the held solve now pins the points (inverse weight 0) and solves the radius component alone, so it no longer damps as try_size's unpinned trial does | another answer as good (both meet Radius 6 within tolerance; nothing a designer sees). But try_size exists to make the same choice as the held general solve, and it no longer does. Possible repair: try_size holds the unrelated points the way the platform now does. Yours to rule |
| 12 | engine fixed_places::two_fixed_things_tied_together_are_one_place_at_the_winners_numbers (10 cells, two fixed things 1.1e-6 apart tied to one point) | refused, naming the two Fixes / held references and the two ties, e.g. failing [1, 2, 10, 11] | refused, naming only the ties: failing [10, 11] | (a) pin_fixed: a pinned Fix row has no residual, so `report.failing` holds only the ties | Worse: the two Coincidents named cannot fail by themselves (without the Fixes they hold), so the sentence names a set that is not a conflict. The edit is still refused and nothing moves. The same class as row 1, the other way |
| 13 | model settle_cost::a_pose_shown_and_thrown_away_settles_nothing_and_costs_no_more_than_on_main (skipped in compare mode, so absent from that run) | main's steps and counts; four-trim held at 130/3683, 23/531, 50/1083 | (a) channel "trim line 1": refused on main, now taken; (b) four-trim's settle counts above held: size 137/3827, trim 33/721, six drag ends 50-60/1135-1355 | (a) not traced: probably the channel sketch now settling to the floor (row 6's channels); (b) the settle's solve-on now takes more iterations to stop (f748b1293 iterate_weighted) | (a) not judged: a Trim main refused is now taken; I owe a probe of what it does and whether the result is right. (b) a cost rise under 30% in counts, on the sketch whose settle cannot reach the floor; nothing a designer sees |
| 14 | app sketch_tools::trial_tests::the_reviewers_close_in_the_channel_solves_its_edit_twice_not_three_times | before-N-156 path: settles 3 | settles 6 (each of its 3 edits now settles twice); the current path is unchanged (2 edits, 2 settles, passes) | the channel's sketch now reaches the floor in the held settle, so settle_stages runs its second stage (N-119), where the old platform stopped at the first | a count in the test's emulation of the old way; the current path costs what it did. Nothing a designer sees |

The full log is runs/tests.log in this folder; the compare log is runs/compare.log.

## Update 00:30 on 2026-12-12: where each row stands

| # | Disposition | Commit / record | Both platforms |
|---|---|---|---|
| 1 | repaired (N-196): a failing row missing by <= 1e-8 of the largest miss is not named; stopgap until conflict1 | 586483c9; KEPT_FAULTS emptied in the records commit | probe 24 -> 3 differing rows, the same 3 on the old platform |
| 2 | accepted (N-190): LEFT typed arc size 10 -> 14, vertical 21 -> 30; ruling 1's kinds at 0; largest move 1.76e-9 | records commit | old: 10 / 21 as recorded |
| 3, 5, 7 | accepted (N-189): 49 files resave differently and save to the same bytes the second and third time; largest move against the listed line 4.31e-7; near-support +2.15e-10 (my 1.06e-7 was measured against main, not the listed line) | records commit | - |
| 4 | repaired (N-196): (b) check_endpoints at the solve's zero; (a) dropped (diff kept: solver-with-a.diff); guard taken out (held nothing) | 098c2e93, 3b712961; four cells of cells.txt corrected | the same four cells refuse on the old platform |
| 6 | repaired: stored pose stands where the settled pose loses a corner | f81dd6fc | - (old opened it already) |
| 8, 9 | for the owner: shelled cone meshed worse by csg_sdf's solve_cell_qef (f748b1293); the bound grew 3.5x and 4.4x; the value got better | tests untouched, still failing | old figures in old-facet.log |
| 10 | repaired: exact paths fill the whole report; axes asserted by their meaning | 1945b26d, d17044d8 | n/a (the old platform's Report has no such fields) |
| 11 | repaired: try_size holds points by Fix | d863e521 | old: passes |
| 12 | repaired: the Fix rows holding a failing row's points are named | ec3795e3 | old: passes |
| 13 | (a) right: hand figures (dof 0 + 3 independent - 0 = 3; x = -9); (b) counts <= 1.43x held; CPU 61.05 s old, 9.40 s new | records commit | - |
| 14 | before path 3 -> 6, and the current path 2 -> 4 (misreported earlier; the platform's, the same without repairs); asked | waiting for a ruling | - |

## Update 01:05 (N-199 carried out)

- Records commit 5282a742 (records only); merge of main 078821b9; final run from 01:00 under four threads.
- Row 14: the present way's settles 2 -> 4 with its comment. The staircase test (same text on both platforms) asserts two settles an edit and passes on both. CPU of the channel close test: 39.59 s user (v0.34.2's platform), 1.48 s (57c69fb07).
- Rows 8/9: KEPT_FAULTS in engine tests/common/facet_cases.rs, used by facet_table and app mass_properties. Each cell is held at its step (100, 1000) and as still beyond the rule. Rule-out: on v0.34.2's platform both tests fail on both cells.
  Window, hidden, frames in frames/{old,new}-cone{1,2}.png: "about 900"/"about 900" and "about 1500"/"about 1000" until exact, then 861.017 / 1446.274 on both. The frames are of the exact body; the slivers do not show. The frames differ by 2783 of 4.33M bytes.
  STL before exact: 862.1772/864.7724 and 1450.1707/1464.1139 (old/new). The exact body's STL is refused on both ("A feature is too fine for STL ...").
- Row 13(a): channel trim line 1 refused -> taken (settle_cost-main.tsv). Row 13(b): HELD counts with revision.

## Update (row 12 repaired again, 7c75e5f8)

- Final run on 078821b9, four threads: suite 2527 passed / 1 failed / 8 ignored (01:00:37-05:46:50). The failure was dimensions' a_dimension_is_named_with_its_value... ("Fix: Point 1" named). Build ok. Volumes: 39 bodies, all as recorded (05:46:52-05:53:11). Demos 34/34 (05:53:11-06:22:11).
- The cell was turned by ec3795e3: with the holders taken out it passes and fixed_places fails. On 2528fb2a it passed. My narrow runs after ec3795e3 left out model's dimensions test crate.
- Draft 1 (a whole solve of the edit per held Fix) was right on the sentences but failed settle_cost: the channel's refused Horizontal(1) went from 7 calls / 125 iterations to 11 / 520. Replaced by reading Report.conflicts (Conflicting / GeometricallyImpossible groups), which adds no solve.
- Compare mode (SOLID_SKETCH_COMPARE=1) also fails at 078821b9 without this change: fully_fixed_edits (Radius 2 16.4999999985 vs reference 16.4999999970; it failed in compare mode on 2528fb2a too), and worker_snapshots dimension_worker (Radius 2 3.62499999937 vs 3.62499999812; it passes with d863e521, row 11, taken out). sketch_more's pattern_direction::five_ring... fails in compare mode at 078821b9 and at 7c75e5f8 every time (Radius 5 40 vs reference 39.999999998976); it passes with d863e521 taken out. My earlier 3-of-3 pass ran --lib, which does not hold that cell.


## Hand-back detail

- Commits on port1 since 2528fb2a: 1945b26d (row 10), d863e521 (row 11), ec3795e3 (row 12), f81dd6fc (row 6), 098c2e93 (row 4b), 586483c9 (row 1), 3b712961 (guard out), d17044d8 (row 10 axes), 5282a742 (records only), 078821b9 (merge of main 0a2c63af), 7c75e5f8 (row 12 repaired). Facade: 9e9883ea alone. Lock: 3b678ffe (its message says makepad-platform where it should say makepad-hal).
- Final run, 078821b9, four threads: suite 2527/1/8 in 4 h 46 min; build ok; volumes 39 as recorded in 6 min; demos 34/34 in 29 min. v0.34.2 old: 2500/0/8. 2528fb2a (six jobs, before N-195): 2487/13/8.
- After 7c75e5f8, four threads: engine 453/0/0 (7 min); model 832/0/4 (57 min); model with compare 829/3/4 (66 min; the three are above, from d863e521 and from before); app refusal tests 305/0 (2 min). These were chosen by name: dimensions::, sketch_tools::, sketch_trim::, sketch_copies::, fields:: hold every app test that asserts a sketch refusal's words (grep "Conflicts with" / "cannot all hold" finds only sketch_tools::demo_tests).
- Every record line the records commit changes is listed in its message, grouped by ruling: git show 5282a742.
- Frames: frames/{old,new}-cone{1,2}.png. The slivers do not show: the window shows the exact body.
- Row 4(a): solver-with-a.diff, a possible later improvement of six sentences.
