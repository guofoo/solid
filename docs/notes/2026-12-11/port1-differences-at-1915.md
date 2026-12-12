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
