from placed_step import *
def run(x,mode):
    dh=.0002;t=f'profile-step-{int(x)}-{mode}'
    offset=x if mode in ('absolute','local') else 0.
    sx=offset if mode=='absolute' else 0.
    profile=[(-40,0),(40,0),(40,20),(14,20),(14,20+dh),(6,20+dh),(6,20),(-40,20)]
    g=[item(1,'Stock profile',position=[offset-sx,0.,0.],sketch=dict(plane='xy',next_ids=[9,9,2],points=[dict(id=i+1,at=[sx+a,b]) for i,(a,b) in enumerate(profile)],curves=[dict(id=i+1,number=i+1,type='line',a=i+1,b=(i+1)%8+1) for i in range(8)],outlines=[dict(id=1,curves=list(range(1,9)))],constraints=[])),item(2,'Stock',extrude=dict(sketch=1,height=30.,both=False,draft=0.)),hole(3,2,(offset-10,20,15),4.,6.),item(4,'Copies',pattern=dict(source=3,type='linear',axis='x',spacing=20.,count=2,whole_body=False))]
    if mode=='root':g[-1]['position']=[x,0.,0.]
    f=fixture(t,g)
    with opened(f,t) as w:
        print('PROFILE',t,'stock',show(w,'Stock'),'seed',show(w,g[-2]['name']),'pattern',show(w,'Copies'),[b for b in w.buttons() if b.startswith('Copies')]);w.save();env=w.env
    sf=f.with_suffix('.stl');res=subprocess.run([APP,'--export-stl',sf,f],env=env,text=True,capture_output=True,timeout=HANG);print('PROFILE STL',t,res.returncode,res.stdout,res.stderr)
    if sf.exists():
        tri=triangles(sf)
        for u in (x-10,x+10,x+20):print('PROFILE RAY',t,u,sections(tri,1,(u+.1,15.02)))
if __name__=='__main__':
    for x in (0.,1000000.):
        for mode in ('absolute','local','root'):wrap(run,x,mode)

