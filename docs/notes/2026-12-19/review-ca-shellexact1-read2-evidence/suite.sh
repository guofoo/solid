#!/bin/bash
/bin/bash "$R/run.sh" query test --release --offline -p makepad-csg-brep-model --lib query::
/bin/bash "$R/run.sh" seam test --release --offline -p makepad-csg-brep-model --test kernel_seam_trims --test face_width
/bin/bash "$R/run.sh" engine test --release --offline -p solid-engine --no-fail-fast
/bin/bash "$R/run.sh" tracked test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes
started=$(/bin/date +%s)
/bin/date >> "$R/times"
tools/gate/volumes.sh > "$R/volumes.log" 2>&1
/bin/echo "volumes $? $(($(/bin/date +%s)-started))" >> "$R/times"
/bin/bash "$R/run.sh" guards test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
