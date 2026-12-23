from pathlib import Path
import os
D=Path(os.environ['D'])
p=D/'matrix.rs'
s=p.read_text().replace('if kind=="half"','if matches!(kind,"half"|"minimum")').replace('if kind=="strip"','if matches!(kind,"strip"|"minimum")')
s=s.replace(' eprintln!("START {row}");',' if std::env::var_os("SMALL").is_some()!=row.starts_with("minimum"){continue;}\n eprintln!("START {row}");')
p.write_text(s)
p=D/'planes.py'
p.write_text(p.read_text().replace("kind=='half'", "kind in ('half','minimum')").replace("kind=='strip'", "kind in ('strip','minimum')"))
p=D/'cases.py'
p.write_text(p.read_text()+" row('minimum',kind='minimum')\n")
p=D/'compare.py'
p.write_text(p.read_text().replace(" count=Counter()",''' if (D/(trial+'small.out')).exists():
  data.update({name:rest for name,*rest in read(trial+'small','ROW')})
 count=Counter()''').replace('i<49','i<49 or name=="minimum"'))
