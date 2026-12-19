#!/bin/sh
W=/Users/edwardtan/git/solid-new/.worktrees/new/reviewP; O=$W/target/release/build/solid-engine
cd $W/crates/engine || exit 9
date; uptime
while read bin name; do
  for rep in 1 2; do
    echo "== $name rep $rep"
    SOLID_ENGINE_TRACE=1 /usr/bin/time -l $O/$bin --exact $name --test-threads=1 --nocapture 2>&1 | /usr/bin/grep -E "solid-engine\]|test result| real |user|sys" | /usr/bin/grep -vE "page|signals|messages|swaps|block|context|instructions|cycles|peak|resident"
  done
done <<LIST
1f5ee819b6abaf7e/out/shell_offset-1f5ee819b6abaf7e the_same_frustum_as_a_primitive_has_the_same_offset_volume
2b09d3764038d636/out/rib-2b09d3764038d636 a_gusset_conforms_to_a_drafted_circular_extrusion
200d06c93fdb562c/out/enclosure-200d06c93fdb562c rounded_sketch_makes_an_exact_open_enclosure
f935dd8e5d2c7849/out/solid_engine-f935dd8e5d2c7849 extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop
LIST
date
