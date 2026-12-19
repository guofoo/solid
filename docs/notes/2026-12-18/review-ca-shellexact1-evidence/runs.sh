#!/bin/bash
/bin/bash "$REVIEW/run.sh" facade test --release --offline -p makepad-csg-brep-model --lib --test corners --test corpus --test unmade_refused -- loft shell
/bin/bash "$REVIEW/run.sh" guards test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
/bin/bash "$REVIEW/run.sh" tracked test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes
/bin/bash "$REVIEW/run.sh" engine test --release --offline -p solid-engine --no-fail-fast
