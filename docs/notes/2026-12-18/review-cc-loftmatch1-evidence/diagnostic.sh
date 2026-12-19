cd "$REVIEW/copy"
source_file=crates/engine/src/sections.rs
/bin/cat "$REVIEW/new.rs" "$REVIEW/diagnostic.txt" > "$source_file"
start=$(/bin/date +%s)
/bin/date >> "$REVIEW/private.times"
command cargo test --release --offline -p solid-engine --lib inspect_sample_start -- --nocapture > "$REVIEW/diagnostic.log" 2>&1
echo "diagnostic exit $? $(($(/bin/date +%s)-start)) seconds" >> "$REVIEW/private.times"
/bin/date >> "$REVIEW/private.times"
/bin/cp "$REVIEW/new.rs" "$source_file"
/usr/bin/grep 'DIAG' "$REVIEW/diagnostic.log"
