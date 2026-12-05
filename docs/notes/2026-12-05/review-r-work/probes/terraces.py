from design import *
from side import multipoint
from skew import show
from stl_sections import sections,triangles
def make(mode,depth,op,repeat):
    sk,st,_,_=multipoint(2,20);st['shape']['width']=80.
    pts=([(-25,-6),(-10,6)] if mode=='pair' else [(-10,6)])
    sk['sketch'].update(next_ids=[len(pts)+1,1,1],points=[dict(id=i+1,at=list(p)) for i,p in enumerate(pts)])
    items=[sk,st];root=2
    for x,z,low in [(-10,-6,2.),(10,6 if op=='Circular' else -6,float(depth))]:
        if not low:continue
        ui=len(items)+1;items.append(box(ui,'Pocket tool '+str(ui),8.,2*low,8.,(x,20,z)))
        items.append(item(ui+1,'Pocket '+str(ui),combine=dict(mode='cut',inputs=[root,ui])));root=ui+1
    hi=len(items)+1;h=hole(hi,root,(-10,18,-6),4.,6.);h['name']='Drill'
    if mode!='face':h['hole'].pop('at');h['hole'].update(sketch=1,**{'from':'front'})
    items.append(h)
    if repeat:
        if op=='Linear':rp=dict(pattern=dict(source=hi,type='linear',axis='x',spacing=20.,count=2,whole_body=False))
        elif op=='Mirror':rp=dict(mirror=dict(source=hi,plane='yz',keep=True,offset=0.,whole_body=False))
        else:rp=dict(pattern=dict(source=hi,type='circular',axis='y',center=[0,0,0],angle=360.,count=2,whole_body=False))
        items.append(item(hi+1,'Copies',**rp))
    return items
def run(mode,depth,op,repeat=True):
    tag=f'terrace-{mode}-{depth}-{op}-'+('pattern' if repeat else 'seed')
    g=make(mode,depth,op,repeat);p=fixture(tag,g)
    stock=48000-64*(2+depth);upper=mode=='pair'
    removed=6*(1+upper) + (6*upper+(max(0,6-(depth-2)) if depth>=2 else 0) if repeat else 0)
    want=stock-4*pi*removed
    with opened(p,tag) as w:
        nm=g[-1]['name'];n,about,st=show(w,nm);bs=[b for b in w.buttons() if b.startswith(nm)]
        print('TERRACE',tag,'screen',n,'row',bs,'want',round(want,6),'status',st)
        if n=='failed' or any('failed' in s for s in bs):print('SURVIVOR',tag,show(w,'Drill'))
        saved(w)
    if depth in (0,4) and op=='Linear':
        f=p.with_suffix('.stl');env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
        r=subprocess.run([APP,'--export-stl',f,p],timeout=HANG,env=env,text=True,capture_output=True);print('CLI',tag,r.returncode,r.stdout)
        if f.exists():
            tris=triangles(f)
            for x,z in ((-25,6),(-10,-6),(-5,6),(10,-6)):print('RAY',tag,x,z,sections(tris,1,(x+.01,z+.02)))
if __name__=='__main__':
    for depth in (0,1,2,4,7,9):
        for op in ('Linear','Mirror','Circular'):
            for mode in ('face','one','pair'):
                if op=='Linear':wrap(run,mode,depth,op,False)
                wrap(run,mode,depth,op)

