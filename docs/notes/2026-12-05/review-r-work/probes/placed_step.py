"""Compare translated copies of a two-level stock; the entire physical drawing is translated along X."""
from design import *
from skew import show
from stl_sections import triangles,sections
def case(x,rise):
    t=f'placed-step-{int(x)}-{rise:g}'
    g=[box(1,'Floor',80,20,30,(x,10,0)),box(2,'Pad',8,rise,8,(x+10,20+rise/2,-6)),item(3,'Stepped stock',combine=dict(mode='union',inputs=[1,2])),hole(4,3,(x-10,20,-6),4.,6.),item(5,'Copies',pattern=dict(source=4,type='linear',axis='x',spacing=20.,count=2,whole_body=False))]
    p=fixture(t,g);expected=48000+64*rise-24*pi
    with opened(p,t) as w:
        stock=show(w,'Stepped stock');seed=show(w,g[3]['name']);done=show(w,'Copies')
        print('PLACED STEP',t,'expect',expected,'stock',stock,'seed',seed,'copies',done,'row',[b for b in w.buttons() if b.startswith('Copies')],w.texts('begins inside','under a','volume','higher than')[-3:]);saved(w);env=w.env
    stl=p.with_suffix('.stl');r=subprocess.run([APP,'--export-stl',stl,p],env=env,timeout=HANG,capture_output=True,text=True);print('PLACED STL',t,r.returncode,r.stdout.strip(),r.stderr.strip())
    if stl.is_file():
        tri=triangles(stl)
        for xx in (x-10,x+10):print('PLACED RAY',t,xx,sections(tri,1,(xx+.1,-5.98)))
if __name__=='__main__':
    for rise in (.0002,.002,.02):
        for x in (0.,10000.,100000.,1000000.,10000000.):wrap(case,x,rise)

