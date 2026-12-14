from pathlib import Path
import os,subprocess,re
r=Path(os.environ['R'])
def diff(*paths):
    return subprocess.check_output(['git','diff','HEAD^^','HEAD','--',*paths],text=True)
def split(path):
    return re.split(r'(?=^@@ -)',diff(path),flags=re.M)
p='crates/engine/src/part_reference/solve.rs'
head,diam,*rest=split(p)
head2,*guard,test=split('app/src/mass_properties.rs')
tests={'drop-arc':head+diam,'drop-volume':diff('crates/model/src/document/sketch.rs','crates/engine/src/bindings.rs','crates/engine/src/bindings/sketch.rs','crates/engine/src/digits.rs','crates/engine/src/display.rs','crates/engine/src/lib.rs','crates/engine/src/mesh_engine.rs')+head+''.join(rest),
'drop-release':diff('crates/model/src/document/sketch/references.rs'),
'drop-delete':diff('app/src/dimensions.rs'),'drop-guard':head2+''.join(guard)}
for k,v in tests.items():
    (r/(k+'.diff')).write_text(v)
