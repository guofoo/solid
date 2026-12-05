#!/bin/bash
# Reviewer U: each repair taken out alone in the private copy, then the branch's lever tests.
R=/private/tmp/claude-501/s/283008210176/scratchpad/reviewU
cd $R/copy
run() { # name file old new
  name=$1; f=$2
  cp $f $f.orig
  python3 -I -c "import sys;p,o,n=sys.argv[1:];s=open(p).read();assert s.count(o)==1,(p,o);open(p,'w').write(s.replace(o,n))" "$f" "$3" "$4" || { echo "PATCH FAILED $name"; return; }
  echo "== $name $(date)"
  CARGO_BUILD_JOBS=6 CARGO_TARGET_DIR=$R/target-copy cargo test --release --offline -p solid-model --test lever_fillet -- --test-threads=3 > $R/probes/out-$name.log 2>&1
  echo "exit $?"; grep -E "^test |test result|cells failed|panicked" $R/probes/out-$name.log | head -20
  mv $f.orig $f
}
run names crates/engine/src/exact.rs "        names::qualify_shared_edges(worker, &steps, stop, &mut mesh, &named_members, &properties.edges, &multiplicity)?;" "        // review U: names taken out"
run height crates/engine/src/exact/boss_fillet.rs "    let body = worker.display_properties(steps.clone(), stop)?;" "    if true { return Ok(None); }
    let body = worker.display_properties(steps.clone(), stop)?;"
run outward crates/engine/src/exact/boss_fillet.rs "    if dot(radial, [n.x, n.y, n.z]) <= 0. {" "    if false && dot(radial, [n.x, n.y, n.z]) <= 0. {"
run trivertex crates/engine/src/finish.rs "                        if [a, b].iter().any(|p| *p == start || *p == end) {" "                        if false && [a, b].iter().any(|p| *p == start || *p == end) {"
echo "done $(date)"
