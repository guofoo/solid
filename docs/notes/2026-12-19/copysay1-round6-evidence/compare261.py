from pathlib import Path
import os
r=Path(os.environ['R'])
for tag in ['head','out']:
 p=r/tag/'crates/model/tests/copykept/records.rs'
 a=p.read_text()
 a=a.replace('        let got = &doc.item(id).unwrap().pick_names;', '''        let got = &doc.item(id).unwrap().pick_names;
        println!("PROBE\\t{stage}\\t{holder:?}\\t{:?}\\t{}\\t{:?}\\t{:?}", bodies(doc),
            got.iter().flatten().any(|p| !p.removed_repeats.is_empty()),shown(doc,id),notices(doc));''')
 a=a.replace('            if let Err(e) = read_cell(holder, id, &raw, &control, &expected, &said, &path) {','''            println!("CELL {holder:?} {case} {bad}");
            if let Err(e) = read_cell(holder, id, &raw, &control, &expected, &said, &path) {''')
 p.write_text(a)
