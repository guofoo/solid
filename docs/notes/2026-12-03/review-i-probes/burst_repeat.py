import os,sys,subprocess,shutil,time,json
from pathlib import Path
o=Path(os.environ['O']);p=o/'burst-return.solid';shutil.copyfile('docs/notes/2026-12-03/by-hand-7/bracket.solid',p)
env={**os.environ, 'TMPDIR':str(o/'tmp'),'MAKEPAD_HIDE_WINDOWS':'1','MAKEPAD_WINDOW':'1600x1000@1','SOLID_DATA_DIR':str(o/'data'/'burst'),'SOLID_LOCK_DIR':str(o/'locks'/'burst')}
with (o/'burst-app.log').open('w') as log:
    w=subprocess.Popen(['./target/release/solid','--remote',p],env=env,stdout=log,stderr=log)
    sys.argv=['burst',str(w.pid)]
    ctx={};exec((o/'probes/status_extra.py').read_text().split('t=threading.Thread')[0],ctx)
    rc,press,field,until,settled=[ctx[n] for n in ['rc','press','write_size','until','settled']]
    try:
        end=time.monotonic()+ctx['gate']
        while time.monotonic()<end:
            try:
                if 'Chamfer 1' in rc('ui'):break
            except RuntimeError:pass
        press('Chamfer 1');until(lambda s,r:'volume ' in rc('ui','find','role=static_text'),'settled panel')
        for i in range(12):
            ctx['label']=f'burst {i}'
            field('15');field('1');press('Save');until(lambda s,r:s.startswith('Saved '),'save receipt')
            size=next(it['chamfer']['size'] for it in json.loads(p.read_text())['items'] if 'chamfer' in it)
            print('persisted',size,ctx['snapshot'](),flush=True)
            if size!=1:field('1')
            settled()
    finally:
        rc('quit');print('exited',w.wait(timeout=ctx['gate']),flush=True)
