source $D/env
export SOLID_ENGINE_TRACE=1
dd_probe additional
dd_probe width3
for t in $M $S;do
 (cd "$t"; if [ "$t" = "$S" ]; then run="!m.finish_runs.is_empty()"; git diff --exit-code || exit 1; python3 $D/meter.py || exit 1; else run=false; fi
 sed "s/RUNS/$run/g" "$D/later.rs" > crates/model/tests/dd_probe.rs
 dd_run "later-${t##*/}" cargo test --offline --release -p solid-model --test dd_probe -- --nocapture --test-threads=1
 /bin/mv crates/model/tests/dd_probe.rs "$D/later-${t##*/}.rs"
 if [ "$t" = "$S" ];then python3 $D/meter.py restore;git diff --exit-code;fi)
done
