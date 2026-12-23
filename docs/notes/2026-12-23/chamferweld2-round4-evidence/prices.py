from pathlib import Path
import os
d=Path('crates/model/tests/chamfer_weld')
for name in ('contact','main'):
 p=d/(name+'.rs');s=p.read_text()
 key='key' if name=='contact' else 'name'
 coord='p' if name=='contact' else 'c'
 indent='            ' if name=='contact' else '        '
 needle=indent+'let good ='
 assert s.count(needle)==1
 s=s.replace(needle,indent+'''eprintln!("PRICES\\t{'''+key+'''}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{:?}\\t{dc}",m.exact,v.value,v.error,a.value,a.error,'''+coord+''');
'''+needle)
 s=s.replace('Err(_) => continue,','Err(_) => { eprintln!("PRICES\\t{key}\\tfailed"); continue; },').replace('Err(e) => {\n                assert!(', 'Err(e) => {eprintln!("PRICES\\t{name}\\tfailed");\n                assert!(')
 p.write_text(s)
