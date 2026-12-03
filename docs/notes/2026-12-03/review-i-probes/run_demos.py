from pathlib import Path
import os,sys,subprocess
o=Path(os.environ['O'])
src=Path(sys.argv[1]).resolve()
tag=sys.argv[2]
for v in ('25','30','31','33'):
    d=o/tag/v
    d.mkdir(parents=True, exist_ok=True)
    # Same script, inserted private app data and locks after its own setup.
    script=(src/f'demos/v0.{v}.sh').read_text()
    start=script.index('python3 ')
    script=script[start:].split("<<'PY'\n",1)[1].rsplit('\nPY',1)[0]
    probe=o/'probes'/f'{tag}-v{v}.py'
    probe.write_text(script)
    env={**os.environ,'SOLID_TEST_HANG_SECONDS':(Path.cwd()/'tools/gate/hang-seconds').read_text().strip(),'SOLID_DATA_DIR':str(d/'data'),'SOLID_LOCK_DIR':str(d/'locks'),'MAKEPAD_HIDE_WINDOWS':'1','TMPDIR':str(o/'tmp')}
    with (d/'demo.log').open('w') as log:
        p=subprocess.run(['python3','-I',probe,src,d],env=env,stdout=log,stderr=log)
    print(v,p.returncode,flush=True)
