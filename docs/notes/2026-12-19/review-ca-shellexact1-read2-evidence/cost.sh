#!/bin/bash
cd "$R/head"
python3 "$R/instrument.py" || exit 2
/bin/bash "$R/run.sh" cost run --offline --release -p solid-engine --example costs -- "$REVIEW"/parts/bare-{taper,straight}.step || exit 3
/bin/bash "$R/run.sh" shellcost test --release --offline -p solid-engine --test shellexact1 -- table_2 --nocapture || exit 4
/bin/bash "$R/run.sh" gatecost test --release --offline -p solid-model --test volumes -- --nocapture
