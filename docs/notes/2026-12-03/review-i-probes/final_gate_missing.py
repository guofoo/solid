from pathlib import Path
import os,subprocess,re
o=Path(os.environ['O']);r=Path.cwd();d=o/'gate-missing-real'
(d/'demos/lib').mkdir(exist_ok=True,parents=True);(d/'target').mkdir(exist_ok=True)
for rel in ['tools','demos/v0.12.sh','demos/lib/gate.sh']:
    f=d/rel
    if not f.exists():f.symlink_to(r/rel)
if not (d/'target/release').exists():(d/'target/release').symlink_to(o/'gate-full/target/release')
for kind in ['default','explicit']:
    folder=d/'explicit';args=[] if kind=='default' else [str(folder)]
    env={**os.environ,'TMPDIR':str(o/'demo-tmp'),'REVIEW_BIN':str(r/'target/release/solid'),'MAKEPAD_HIDE_WINDOWS':'1','SOLID_DATA_DIR':str(d/'data'),'SOLID_LOCK_DIR':str(d/'locks')}
    # v0.12 unsets SOLID_DATA_DIR, so the launcher must restore it even with an explicit folder.
    if args:env['SOLID_DEMO_OWN_FOLDER']=str(folder)
    p=subprocess.run(['/bin/sh',d/'demos/v0.12.sh',*args],env=env,text=True,capture_output=True)
    folder=Path(re.search('output in (.+)',p.stdout)[1]);print(kind,p.returncode,'PASS seen',bool(re.search('^PASS$',p.stdout,re.M)),'folder exists',folder.exists(),'file', (folder/'plate.solid').exists(),p.stderr,flush=True)
    assert p.returncode==0 and not re.search('^PASS$',p.stdout,re.M) and 'measure.sh' in p.stderr
    assert folder.exists()==bool(args)
