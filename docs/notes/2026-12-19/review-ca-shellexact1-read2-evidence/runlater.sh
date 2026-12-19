#!/bin/bash
cd "$R/head"
/bin/bash "$R/run.sh" redquery test --release --offline -p makepad-csg-brep-model --lib closed_rim_trim_gap_matches_dense_distance_at_both_ends
/bin/bash "$R/run.sh" redengine test --release --offline -p solid-engine --test shellexact1 -- imported_flat_spline_body_with_hole_holds_hand_digits
git apply -p3 --directory=lab/facade "$R/seam.diff" || exit 2
/usr/bin/cmp lab/facade/src/query.rs vendor/csg_brep_model/src/query.rs || exit 3
/bin/bash "$R/run.sh" backquery test --release --offline -p makepad-csg-brep-model --lib query::
/bin/bash "$R/run.sh" backengine test --release --offline -p solid-engine --test shellexact1
