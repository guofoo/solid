from pathlib import Path
import subprocess,os
o=Path(__file__).resolve().parents[1];base=o/'baseline';base.mkdir(exist_ok=True)
with (o/'baseline.tar').open('wb') as f:subprocess.run(['git','archive','c8ae5172'],stdout=f,check=True)
subprocess.run(['tar','xf',o/'baseline.tar','-C',base],check=True)
env=dict(os.environ,CARGO_BUILD_JOBS='6')
subprocess.run(['cargo','build','--release','--offline','-p','solid-model'],cwd=base,env=env,check=True)
print('BASE LIBS READY',flush=True)
q=subprocess.run(['tools/gate/volumes.sh'],cwd=base,env=env)
(o/'base-volumes.status').write_text(str(q.returncode))
