set -eu
for side in batch9 head9; do
 rev=fe5a3058; if [ "$side" = head9 ];then rev=63cc068d;fi
 mkdir -p "$D/$side"
 git archive "$rev" | tar -x -C "$D/$side"
 mkdir -p "$D/$side/crates/model/examples"
done
(cd "$D/batch9"; cargo build --release --offline -p solid-model > "$S/build.log" 2>&1)
