set -eu
bash "$S/sync.sh"
R="$S"
source "$D/r3/functions.sh"
(cd "$D/head9"; measure_run target cargo test --release --offline -p solid-model --test copy_frames -- extents::)
for x in both sweep;do
 cp "$S/head9-$x.log" "$S/base-$x.log"
 bash "$S/run.sh" "$x" head9
 cp "$S/head9-$x.log" "$S/after-$x.log"
 cp "$S/base-$x.log" "$S/head9-$x.log"
done
