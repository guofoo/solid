#!/bin/bash
set -e
src=crates/engine/src/shell.rs
mitres=crates/engine/src/shell/mitres.rs
git show HEAD^:"$src" >"$src"
bash "$P/run2.sh" out2 cargo test --release --offline -p solid-model --test shell_documents steps:: || tail -14 "$P/out2.out"
git show HEAD:"$src" >"$src"
sed -i '' 's/if limit <= -f.shift {/if limit <= -f.shift - t_for_test() {/' "$mitres"
sed -i '' 's/ - t_for_test()/ - f.shift/' "$mitres"
bash "$P/run2.sh" late_bevel cargo test --release --offline -p solid-model --test shell_documents steps:: || tail -14 "$P/late_bevel.out"
git show HEAD:"$mitres" >"$mitres"
git diff --exit-code
bash "$P/run2.sh" model2 cargo test --release --offline -p solid-model --test shell_documents --test shell_walls
bash "$P/run2.sh" files2 cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
bash "$P/run2.sh" volumes2 tools/gate/volumes.sh
bash "$P/run2.sh" engine_after cargo test --release --offline -p solid-engine
