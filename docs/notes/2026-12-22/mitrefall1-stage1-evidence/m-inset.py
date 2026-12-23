from pathlib import Path
p=Path('crates/model/tests/mitre_measure.rs')
s=p.read_text().replace('add_boss_or_pocket(&mut d, b, 40., [x, y]', 'add_boss_or_pocket(&mut d, b, if cmd=="island"{24.}else{40.}, [x, y]')
s=s.replace('    let mut stocks = vec![];', '''    let in_pocket=std::env::var_os("POCKET_FLOOR").is_some();
    if in_pocket { docs.clear(); }
    let mut stocks = vec![];''')
s=s.replace('for (kind, steps, open, events) in layouts(k) {','''let arrangements=if in_pocket {
            vec![("island", vec![Step("cut",0.,0.,80.,54.,16.),Step("island",0.,0.,16.,8.,9.)],false,vec![4.])]
        } else { layouts(k) };
        for (kind, steps, open, events) in arrangements {''')
p.write_text(s)
