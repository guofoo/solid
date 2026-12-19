from pathlib import Path
import os,subprocess
p=Path(os.environ["P"])
for h in ["0.0005","0.001","0.003","0.01","0.1","0.5"]:
 (p/f'alias{h}.step').write_bytes(subprocess.check_output([p/'high',h]))
s=(p/'cb.rs').read_text()
s=s[:s.index('fn probe(')]+(p/'alias-probe.rs').read_text()
s=s.replace('//!','//')
(p/'alias.rs').write_text(s)
f=p/'br/crates/engine/src/exact/import.rs'
f.write_text(Path('crates/engine/src/exact/import.rs').read_text()+'\n#[cfg(test)] mod cb_rails { include!(r"'+str(p/'alias.rs')+'"); }\n')
