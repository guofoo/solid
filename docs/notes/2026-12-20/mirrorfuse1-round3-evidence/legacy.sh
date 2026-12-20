set -eu
source "$D/r3/functions.sh"
export R="$S" CI_OUT="$D/r3/after"
cp "$D/law/crates/model/tests/ci_r3.rs" "$D/head9/crates/model/tests/ci_r3.rs"
sed '/^ for row in \["Hole","Extrude"\]/{s/.*/}/;q;}' "$D/law/crates/model/examples/r3bytes.rs" > "$D/head9/crates/model/examples/oldbytes.rs"
cd "$D/head9"
for tag in main tracked;do
 export CI_OPEN=$tag
 measure_run "ci-$tag" cargo test --release --offline -p solid-model --test ci_r3 -- --ignored --exact ci_open --nocapture
 grep 'same-bytes=' "$S/ci-$tag.log" > "$S/current-$tag"
 grep 'same-bytes=' "$D/r6/ci-$tag.log" > "$S/prior-$tag"
 wc -l "$S/current-$tag"
 diff -u "$S/prior-$tag" "$S/current-$tag" > "$S/delta-$tag" || true
 wc -l "$S/delta-$tag"
done
measure_run bytes env R="$D/r3" cargo run --release --offline -p solid-model --example oldbytes -- joined9
for tag in main tracked; do diff -qr "$D/r3/bytes-main/$tag" "$D/r3/bytes-joined9/$tag";done
