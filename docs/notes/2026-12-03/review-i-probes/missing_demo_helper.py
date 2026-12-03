from pathlib import Path
import os,subprocess,re
o=Path(os.environ['O']);r=Path.cwd();d=o/'gate-missing-helper';(d/'demos/lib').mkdir(exist_ok=True,parents=True);(d/'target/release').mkdir(exist_ok=True,parents=True)
for rel in ['tools','demos/v0.12.sh','demos/lib/gate.sh']:
    dst=d/rel
    if not dst.exists():dst.symlink_to(r/rel)
# Failure precedes the first launch. These wrappers additionally refuse any launch.
for name in ['solid','solid-remote']:
    p=d/'target/release'/name;p.write_text('#!/bin/sh\nexit 91\n');p.chmod(0o755)
for kind in ['default','given']:
    folder=d/'explicit';args=[] if kind=='default' else [str(folder)]
    p=subprocess.run(['/bin/sh',d/'demos/v0.12.sh',*args],env={**os.environ,'TMPDIR':str(o/'demo-tmp')},text=True,capture_output=True)
    folder=Path(re.search('output in (.+)',p.stdout)[1]);print(kind,p.returncode,p.stdout,p.stderr,'output exists',folder.exists(),'PASS seen',bool(re.search('^PASS$',p.stdout,re.M)),flush=True)
    assert p.returncode==0 and not re.search('^PASS$',p.stdout,re.M) and 'measure.sh' in p.stderr
    assert folder.exists()==(kind=='given')
