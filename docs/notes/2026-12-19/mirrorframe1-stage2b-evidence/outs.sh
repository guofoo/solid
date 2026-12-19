set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
work="$PWD"
cd "$D/../law"
frames=crates/engine/src/names/frames.rs
file=crates/model/src/file.rs
restore_frames(){
 cp "$work/$frames" "$frames"
 cp "$work/$file" "$file"
}
trap restore_frames EXIT
probe_test(){
 local tag=$1
 shift
 local start=$(date +%s)
 date; echo "$tag"
 local code=0
 cargo test --release --offline -p solid-model --test copy_frames -- "$@" > "$D/$tag.stdout" 2> "$D/$tag.stderr" || code=$?
 echo "$tag $code $(($(date +%s)-start))" >> "$D/elapsed"
 grep -A1 'panicked at' "$D/$tag.stdout" || tail -6 "$D/$tag.stdout"
 if [ "$code" != 101 ] || ! grep -q 'panicked at' "$D/$tag.stdout";then tail -15 "$D/$tag.stderr";exit 1;fi
 restore_frames
}
python3 - <<'PY'
from pathlib import Path
p=Path('crates/engine/src/names/frames.rs')
s=p.read_text();p.write_text(s[:s.index('        let mut name = name.clone();')]+'        name.clone()\n    }\n\n'+s[s.index('    pub(crate) fn datum_frame'):])
PY
probe_test out-capture
python3 - <<'PY'
from pathlib import Path
p=Path('crates/engine/src/names/frames.rs')
s=p.read_text().replace('return self.item_frames.get(&face.item).copied();','''let guessed = self.datum_name(name);
            if !guessed.fixed_to.is_empty() {return self.datum_frame(&guessed)}
            return self.item_frames.get(&face.item).copied();''')
p.write_text(s)
PY
probe_test out-legacy legacy_main
python3 - <<'PY'
from pathlib import Path
p=Path('crates/model/src/file.rs')
s=p.read_text().replace('    validate_inputs(&items, &indices)?;', '''    let off:Vec<_>=items.iter().filter(|it|matches!(it.kind,Kind::Mirror{keep:false,..})).map(|it|it.id).collect();
    for item in &mut items {
        for n in item.pick_names.iter_mut().flatten() {
            if n.fixed_to.is_empty(){
                n.fixed_to=n.faces[0].slots().into_iter().filter_map(|(id,_)|off.contains(&id).then_some(id)).collect();
            }
        }
    }
    validate_inputs(&items, &indices)?;''')
p.write_text(s)
PY
probe_test out-guess legacy_main
date
names=crates/engine/src/names.rs
trap 'restore_frames; cp "$work/$names" "$names"' EXIT
python3 - <<'PY'
from pathlib import Path
p=Path('crates/engine/src/names.rs')
s=p.read_text()
a=s.index('                        Self::Mirror {\n',s.index('fn legacy_frames'))
b=s.index('                        Self::Mirror { solid, .. }',a)
p.write_text(s[:a]+s[b:])
PY
probe_test out-toggle legacy_main
date
