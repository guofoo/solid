#!/bin/zsh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1
F=$R/t4/crates/engine/src/mesh_engine.rs
name=$1; test=$2
/bin/cp $R/t4_mesh_engine.rs.pristine $F
python3 $R/takeout4.py $F $name || exit 9
cd $R/t4
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
echo "start $(date)"
cargo test --release --offline -p solid-engine --lib -- --exact mesh_engine::tests::$test > $R/to4_$name.log 2>&1
echo "exit $?"
echo "end $(date)"
/bin/cp $R/t4_mesh_engine.rs.pristine $F
cmp $F $R/t4_mesh_engine.rs.pristine && echo restored
git -C /Users/edwardtan/git/solid-new show b4852701:crates/engine/src/mesh_engine.rs | cmp - $F && echo "matches b4852701"
/usr/bin/grep -E "panicked|^  left|^ right|test result|^error" $R/to4_$name.log | head -12
