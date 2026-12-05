from pathlib import Path
import os, subprocess,re
o=Path(__file__).resolve().parents[1]
r=Path('crates/model/src/document/sketch/trim/relations.rs')
arch=o/'faults'
p=arch/r
original=p.read_bytes()
try:
    old='let tangent = matches!(relation, Tangent(..));'
    s=original.decode();assert s.count(old)==1
    p.write_text(s.replace(old,'if matches!(relation,Diameter(c,_) if c==id) {continue;}\n            '+old))
    with (o/'mutant-diameter-only.log').open('w') as f:
        result=subprocess.run(['cargo','test','--release','--offline','-p','solid-model','--test','trim_meetings','--','--test-threads=1'],cwd=arch,env=dict(os.environ,CARGO_BUILD_JOBS='6',CARGO_TARGET_DIR=str(arch/'target')),stdout=f,stderr=subprocess.STDOUT)
    (o/'mutant-diameter-only.status').write_text(str(result.returncode))
finally:
    p.write_bytes(original)

