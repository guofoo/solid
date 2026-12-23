from pathlib import Path
p=Path('crates/model/tests/chamfer_weld/motion.rs')
s=p.read_text().replace('                    self.misses.push(format!("{key} refused', '''                    eprintln!("ROW\\t{key}\\tfailed\\t{}",e.message);
                    self.misses.push(format!("{key} refused''').replace('            if let Some(before) = first.replace','''            eprintln!("ROW\\t{key}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{:?}\\t{:?}\\t{dc}",if m.exact{"exact"}else{"about"},hand.v,v.value,v.error,hand.a,a.value,a.error,hand.c,p);
            if let Some(before) = first.replace''')
p.write_text(s)
