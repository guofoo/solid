set -e
src=vendor/csg_brep/src/offset/offset_executive
dst="$D/kernel/src/offset/offset_executive"
cp "$src"/{p2,step_gaps,inset_mitre}.rs "$dst/"
cat "$S/narrow.rs" >> "$dst/inset_mitre.rs"
rustfmt --edition 2021 "$dst/inset_mitre.rs"
for guard in inset operation; do
 if test "$guard" = inset; then
   sed '/let inset_mitre =/,/self.extend_convex_edges();/{/&& self.inset()$/d;}' "$src/p2.rs" > "$dst/p2.rs"
 else
   sed '/let inset_mitre =/,/self.extend_convex_edges();/{/&& self.operation() == OffsetOperation::SolidOffset$/d;}' "$src/p2.rs" > "$dst/p2.rs"
 fi
 diff -u "$src/p2.rs" "$dst/p2.rs" >"$S/$guard$1.diff" || test $? = 1
 result=0
 bash "$S/run.sh" "drop_$guard$1" cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml" --lib inset_fix_leaves || result=$?
 cp "$src/p2.rs" "$dst/p2.rs"
 if test "$result" != 0; then grep -q 'test result: FAILED' "$S/drop_$guard$1.out"; fi
done
