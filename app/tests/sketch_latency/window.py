import os,json,sys,subprocess,time,statistics,re
from pathlib import Path
app=Path(sys.argv[1]); out=Path(sys.argv[2]); remote=app.with_name("solid-remote")
for n,separate in [(20,False),(61,False),(200,False),(200,True)]:
    tag=f"{n}-"+('coincident' if separate else 'shared')
    driver='Length'
    if n==61:
        tag='61-tools'; driver='Diameter'; p=out/(tag+'.solid')
    else:
        points=[dict(id=1,at=[0,0])]; lines=[];constraints=[dict(id=1,type='fix',point=1)]
        def rule(t,**kw):constraints.append(dict(id=len(constraints)+1,type=t,**kw))
        for i in range(n):
            a=len(points)
            if separate and i:
                points.append(dict(id=a+1,at=points[-1]['at']));rule('coincident',a=a,b=a+1);a+=1
            j=i+1;points.append(dict(id=a+1,at=[10*((j+1)//2),10*(j//2)]));lines.append(dict(id=j,type='line',a=a,b=a+1))
            rule('vertical' if i%2 else 'horizontal',curve=j)
            if not i%2:rule('length',curve=j,value=10)
        p=out/(tag+'.solid');p.write_text(json.dumps(dict(format='solid-document',version=10,items=[dict(id=1,name='Sketch 1',position=[0,0,0],rotation=[0,0,0],visible=True,color=[123,150,180],sketch=dict(plane='xz',points=points,curves=lines,constraints=constraints,outlines=[]))])))
    with (out/(tag+'.log')).open('w') as log:
        proc=subprocess.Popen([app,'--remote',p],stdout=log,stderr=log,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_SKETCH_TRACE='1'))
        def rc(*a):return subprocess.run([remote,str(proc.pid),*a],capture_output=True,text=True,timeout=120).stdout
        def wait(fn,desc):
            for _ in range(250):
                s=fn()
                if s:return s
                time.sleep(.04)
            raise RuntimeError((desc,[l for l in rc('ui').splitlines() if '789' in l or 'Length 1 =' in l or 'text_field =' in l][:16]))
        def press(t):
            wait(lambda:'handled:' in rc('ui','act',f'q=role=button name="{t}"','press','wait=1'),t)
        try:
            press('Sketch 1');press('Edit Sketch');press(f'{driver} 1 = 10 mm')
            times=[]
            for v in (11,10,11,10,11,10):
                cur=21-v
                node=wait(lambda:re.search(r'#([a-f0-9]+) text_field ="'+str(cur)+'"',rc('ui','find','role=text_field','nth=2')),str(cur))
                rc('ui','type',f'node={node[1]}',f't={v}','from=0','to=2')
                t=time.monotonic();rc('key','c=ReturnKey','wait=1')
                wait(lambda:f'{driver} 1 = {v} mm' in rc('ui'),str(v))
                times.append(round((time.monotonic()-t)*1000,2))
            print(tag,times,'median',statistics.median(times),flush=True)
        finally:
            rc('quit');proc.wait(timeout=20)
