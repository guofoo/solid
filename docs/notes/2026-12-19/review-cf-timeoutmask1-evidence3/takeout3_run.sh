#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1
cd $R/t3take || exit 2
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
restore() { /bin/cp $R/t3/crates/engine/src/mesh_engine.rs $R/t3/crates/engine/src/draft.rs crates/engine/src/; /bin/cp $R/t3/vendor/csg_brep_model/src/engine.rs vendor/csg_brep_model/src/; }
for V in "$@"; do
  restore
  if [ $V != none ]; then python3 -I $R/takeout3.py $V $R/t3take || exit 3; fi
  OUT=$R/t3_takeout_$V.log
  echo "== $V start $(date)" > $OUT
  if [ $V = c2 ]; then
    cargo test --release --offline -p makepad-csg-brep-model --lib deadline_tests::still_stopping > $OUT.fac 2>&1; echo "== $V facade exit=$? $(date)" >> $OUT
    /usr/bin/grep -E "^test |panicked|test result|^error" $OUT.fac >> $OUT
  fi
  cargo test --release --offline -p solid-engine --lib -- mesh_engine::tests:: > $OUT.lib 2>&1; echo "== $V lib exit=$? $(date)" >> $OUT
  /usr/bin/grep -E "^test |panicked|test result|^error" $OUT.lib >> $OUT
  cargo test --release --offline -p solid-engine --test timeoutmask > $OUT.int 2>&1; echo "== $V int exit=$? $(date)" >> $OUT
  /usr/bin/grep -E "^test |panicked|test result|^error" $OUT.int >> $OUT
done
restore
echo "restored $(date)" >> $R/t3_takeout_restored.log
