export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for target in ${TARGETS:-probe track engine model}; do
 case "$target" in
 probe) args="-p solid-model --test mitre_measure matrix";;
 track) args="-p solid-model --test mitre_measure tracked_shells";;
 engine) args="-p solid-engine --test shell_far --test shell_flat";;
 model) args="-p solid-model --test shell_documents --test shell_walls --test chamfer_runs";;
 esac
 bash "$P/mrun.sh" "$1_$target" cargo test --offline --release --no-fail-fast $args -- --nocapture
 if [ "$target" = probe ] && ! grep -q 'test result: ok' "$P/$1_$target.out"; then exit 1; fi
done
