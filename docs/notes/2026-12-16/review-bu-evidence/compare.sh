#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
set -e
(
cd "$REVIEW/base"
bash "$REVIEW/timed.sh" basebuild cargo build --release --offline -p solid -p solid-remote-client
cargo build --release --offline -p solid-model --message-format=json > "$REVIEW/base-libs.json"
python3 "$REVIEW/compiler.py" oldscan b
bash "$REVIEW/timed.sh" basedemos tools/gate/demos.sh $(rg -il 'shell' demos/*.sh | sort)
)
bash "$REVIEW/timed.sh" oldresults "$REVIEW/oldscan-base" < "$REVIEW/requests"
bash "$REVIEW/timed.sh" newresults "$REVIEW/scan" < "$REVIEW/requests"
bash "$REVIEW/timed.sh" oldwindows python3 "$REVIEW/batch.py" b
bash "$REVIEW/timed.sh" basepick python3 "$REVIEW/pick.py" b 1
