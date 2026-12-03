from pathlib import Path
import os,sys,subprocess,json,shutil,contextlib,re
o=Path(os.environ['O']);base=Path('docs/notes/2026-12-03/by-hand-7/bracket.solid');gate=int(Path('tools/gate/hang-seconds').read_text())
def item(i,name,**kind):
    return dict(id=i,name=name,position=[0,0,0],rotation=[0,0,0],color=[142,100,90],visible=True,**kind)
for case in ['first','rollback','suppress','rebuild']:
    p=o/(case+'.solid')
    if case=='first':
        js=json.loads(base.read_text());rows=[item(1,'Box 1',shape=dict(type='box',width=60.,height=20.,depth=40.)),item(2,'Fillet 1',fillet=dict(source=1,radius=1.,edges=[[0,10,-20]]),suppressed=False)]
        for j in range(8):
            rows.append(item(j+3,f'Hole {j+1}',hole=dict(source=j+2,diameter=2.,depth=None,at=dict(point=[-21+6*j,10,0],normal=[0,1,0])),suppressed=False))
        js.update(items=rows,next_id=11);p.write_text(json.dumps(js))
    else: shutil.copyfile(base,p)
    env={**os.environ,'TMPDIR':str(o/'tmp'),'MAKEPAD_HIDE_WINDOWS':'1','MAKEPAD_WINDOW':'1600x1000@1','SOLID_DATA_DIR':str(o/'data'/case),'SOLID_LOCK_DIR':str(o/'locks'/case)}
    with (o/(case+'-app.log')).open('w') as log:
        proc=subprocess.Popen(['./target/release/solid','--remote',p],env=env,stdout=log,stderr=log)
        print(case,proc.pid,flush=True)
        sys.argv=[sys.argv[0],str(proc.pid)]
        ctx={}
        exec((o/'probes/status.py').read_text().split('t=threading.Thread')[0],ctx)
        rc,press,field,until,settled,snapshot=[ctx[n] for n in ('rc','press','field','until','settled','snapshot')]
        def ready():
            import time
            end=time.monotonic()+gate
            while time.monotonic()<end:
                if proc.poll()!=None:raise ValueError('app exited at startup')
                try:
                    if '3D view' in rc('ui'):return
                except RuntimeError:pass
            raise Exception('waiting for canvas')
        started=False
        try:
            ready(); name='Fillet 1' if case=='first' else 'Chamfer 1';until(lambda s,r:name in r,'tree');press(name)
            until(lambda s,r:'volume ' in rc('ui','find','role=static_text'),'measured input')
            ctx['label']=case;t=ctx['threading'].Thread(target=ctx['monitor']);t.start();started=True
            field('50' if case=='first' else '15')
            if case=='first' or case=='rebuild':
                if case=='rebuild':print('key',rc('key','c=KeyB','ctrl=1','wait=1'),flush=True)
                print(case,settled(name),flush=True)
            if case=='rollback':
                press('Roll Back')
                until(lambda s,r:'Roll Forward' in rc('ui','find','role=button'),'rolled back')
                print('rolled',snapshot(),flush=True)
                press('Roll Forward')
                print('forward',settled(name),flush=True)
            if case=='suppress':
                print(rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1'),flush=True)
                def done(s,r):
                    return any('suppress' in x.lower() for x in r) and not any('(checking)' in x for x in r)
                print('suppressed',until(done,'suppressed and settled'),flush=True)
        finally:
            if started:ctx['stop'].set();t.join()
            if proc.poll() is None:rc('quit')
            print('exited',proc.wait(timeout=gate),flush=True)
