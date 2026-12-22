#!/bin/bash
testfile=crates/model/tests/shell_documents/steps.rs
src=crates/engine/src/shell.rs
direct=crates/engine/src/shell/direct/mod.rs
cp "$testfile" "$P/final_steps.rs"
cp "$src" "$P/final_shell.rs"
cp "$direct" "$P/final_direct.rs"
cat "$P/other.rs" >> "$testfile"
sed -i '' 's/return Ok(Some(tool));/eprintln!("ROUTE block");return Ok(Some(tool));/;s/return Ok(Some(cavity));/eprintln!("ROUTE prism");return Ok(Some(cavity));/;s/if let Some(cavity) = mitres/eprintln!("ROUTE layers");if let Some(cavity) = mitres/' "$src"
sed -i '' 's/convex::build(stock, t, open, false, stop).or_else(|| cells::build(stock, t, open, stop))/convex::build(stock,t,open,false,stop).inspect(|_|eprintln!("ROUTE convex")).or_else(|| cells::build(stock,t,open,stop).inspect(|_|eprintln!("ROUTE cells")))/' "$direct"
bash "$P/run2.sh" other cargo test --release --offline -p solid-model --test shell_documents other_offsets -- --nocapture
cp "$P/final_steps.rs" "$testfile"
cp "$P/final_shell.rs" "$src"
cp "$P/final_direct.rs" "$direct"
awk 'BEGIN{OFS="\t";print "route","document","rawV","rawA","planesV","planesA"} /^ROUTE/{r=$2} /^READ/{print r,$2,$3,$4,$5,$6}' "$P/other.err" > "$P/other.tsv"
