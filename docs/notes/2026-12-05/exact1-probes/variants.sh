#!/bin/bash
cd /private/tmp/claude-501/s/283008210176/scratchpad/exact1/copy
one() { echo "== $1"; env $2 CARGO_TARGET_DIR=../target EXACT1_QUIET=1 EXACT1_R=${R:-16.5} cargo test --release --offline -p solid-model --test exact1_lever -- --nocapture 2>&1 | grep -E "^R |panicked|test result"; }
date
one "as the app builds it" X=1
one "boss at (0,0)" EXACT1_BOSS=0,0
one "boss at the web arc's centre" EXACT1_BOSS=9.990778875622124e-13,0
one "web closed form, boss (0,0)" "EXACT1_WEB=1 EXACT1_BOSS=0,0"
one "web closed form, boss as stored" EXACT1_WEB=1
one "every sketch solved on to tolerance 0" EXACT1_TIGHT=1
date
