#!/bin/bash
bash "$D/run.sh" kernel cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml
bash "$D/run.sh" facade cargo test --release --offline -p makepad-csg-brep-model
bash "$D/run.sh" model cargo test --release --offline -p solid-model --test shell_documents --test shell_walls
bash "$D/run.sh" volumes tools/gate/volumes.sh
bash "$D/run.sh" engine cargo test --release --offline -p solid-engine
