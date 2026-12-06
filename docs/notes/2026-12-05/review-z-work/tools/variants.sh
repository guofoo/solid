#!/bin/bash
# Reviewer Z: each ruling taken out alone, in the private copy (git archive 5d48141f).
Z=/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ
cd $Z/head || exit 1
. $Z/tools/sets.sh
mkdir -p $Z/rz-tests-aside; mv crates/model/tests/rz_*.rs crates/engine/tests/rz_*.rs $Z/rz-tests-aside/ 2>/dev/null
patch() { python3 -I -c "import sys;p,o,n=sys.argv[1:];s=open(p).read();assert s.count(o)==1,(p,o,s.count(o));open(p,'w').write(s.replace(o,n))" "$@" || exit 3; }
save() { for f in "$@"; do cp $f $f.orig; done; }
restore() { for f in "$@"; do mv $f.orig $f; touch $f; done; }
run() { # name
  name=$1; echo "== $name $(date)"
  CARGO_BUILD_JOBS=6 CARGO_TARGET_DIR=$Z/target-head cargo test --release --offline -p solid-engine --no-fail-fast > $Z/var-$name-engine.log 2>&1; echo "engine exit $?"
  CARGO_BUILD_JOBS=6 CARGO_TARGET_DIR=$Z/target-head cargo test --release --offline -p solid-model --no-fail-fast $MODEL_ARGS > $Z/var-$name-model.log 2>&1; echo "model exit $?"
  grep -hE "^test result|^     Running" $Z/var-$name-engine.log $Z/var-$name-model.log | paste - - | awk '{print $2, $0}' | grep -v " 0 failed" | cut -c1-200
  grep -hE "^test .* FAILED$" $Z/var-$name-engine.log $Z/var-$name-model.log | sort | uniq
  echo "== $name end $(date)"
}
S=crates/engine/src/sketch/solver/settle.rs
F=crates/model/src/file.rs
P=crates/engine/src/part_reference/solve.rs

# ruling 1 alone: only classes with two fixed points are made one (ruling 2's); no shared radius, no typed radius stored as typed
save $S
patch $S "    for class in &classes.points {
        let winner" "    for class in &classes.points {
        if class.iter().filter(|p| fixed.contains_key(p)).count() < 2 { continue; }
        let winner"
patch $S "if let Some(v) = typed_radius(sketch, id) { typed.insert(id, v); }" "if let Some(v) = typed_radius(sketch, id) { if false { typed.insert(id, v); } }"
patch $S "for class in &classes.circles {" "for class in classes.circles.iter().take(0) {"
touch $S; MODEL_ARGS="$SETA" run R1-out; restore $S

# ruling 2 alone: a class holding two fixed points is not made one
save $S
patch $S "    for class in &classes.points {
        let winner" "    for class in &classes.points {
        if class.iter().filter(|p| fixed.contains_key(p)).count() >= 2 { continue; }
        let winner"
touch $S; MODEL_ARGS="$SETA" run R2-out; restore $S

# ruling 3 alone: no solving on to the floor; the merged pose of the adapter's stop stands
save $S
patch $S "    let Ok((mut m, _)) = build_merged(&g, legacy_angles, Some(&merge)) else {" "    if true { return (merged.0, merged.1, SettleOutcome::Floor(0)); }
    let Ok((mut m, _)) = build_merged(&g, legacy_angles, Some(&merge)) else {"
touch $S; MODEL_ARGS="$SETA" run R3-out; restore $S

# ruling 4's flag: opening that settled keeps the old text for a save
save $F
patch $F "if !doc.is_modified() && !settled && doc.unknown_fields" "if !doc.is_modified() && doc.unknown_fields"
touch $F; MODEL_ARGS="$SETB" run R4flag-out; restore $F

# ruling 5's repair: each point of a held curve refreshed alone, as before
save $P
patch $P "            if let (true, Some(q)) = (taken.contains(id), pinned.get(id)) {
                *p = *q;
            }" "            let _ = &taken;
            if let Some(q) = pinned.get(id) {
                if replacing.is_some() || (p[0] - q[0]).hypot(p[1] - q[1]) > crate::SMALLEST_LENGTH { *p = *q; }
            }"
touch $P; MODEL_ARGS="$SETB --test one_pose_lever" run R5-out; restore $P
echo "all done $(date)"
# put my probe tests back
for f in $Z/rz-tests-aside/rz_*.rs; do case $(basename $f) in rz_cases.rs) cp $f crates/engine/tests/;; *) cp $f crates/model/tests/;; esac; done
