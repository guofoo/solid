#!/bin/bash
git status --short
bash "$P/hrun.sh" model cargo test --release --offline -p solid-model --test shell_flush --test shell_mitres --test shell_documents --test shell_corners --test shell_walls --test topo_sections --test topo_far --test chamfer_runs
bash "$P/hrun.sh" units cargo test --release --offline -p solid-engine --lib shell::
bash "$P/hrun.sh" flatfar cargo test --release --offline -p solid-engine --test shell_far --test shell_flat
bash "$P/hrun.sh" volumes tools/gate/volumes.sh
bash "$P/hrun.sh" guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
