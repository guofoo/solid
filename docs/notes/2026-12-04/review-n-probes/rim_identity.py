from design import *
from skew import show
from stl_sections import triangles, sections
def edges(w):return [b for b in w.buttons() if re.match(r'(Chamfer|Hole|Linear Pattern) [1-9]',b)]
def stage(w,n):
    print('STAGE',n,show(w,'Chamfer 1'),edges(w),w.texts('lost','failed','copies cut','wait','volume')[-5:])
    data=w.save();p=WORK/('rim-'+n+'.solid');shutil.copy(w.path,p)
    env=dict(w.env)
    stl=WORK/('rim-'+n+'.stl')
    r=subprocess.run([APP,'--export-stl',stl,p],timeout=HANG,capture_output=True,text=True,env=env);print('EXPORT',n,r.returncode,r.stdout,r.stderr)
    if stl.exists():
        tris=triangles(stl)
        for xx in (-30,-12,6,24):
            print('SECTION',n,xx,'axis',sections(tris,1,(xx+.011,15.02)),'outside shaft',sections(tris,1,(xx+2.50,15.02)))
    print('SAVED PICK',data['items'][-1]);snapframe(w,'rim-'+n)
def run():
    t='rim-identity';p=open_stage(t,'block')
    with opened(p,t) as w:
        v(w,'Linear Pattern 1');w.key('Escape');w.press('Top');w.press('Fit')
        for xy in ((26,-15),(24,-17),(22,-15),(24,-13)):
            point(w,*xy,(80,40,60));print('PICK',xy,w.status())
            if 'edge' in w.status().lower() or 'rim' in w.status().lower():break
        w.press('Chamfer');print('CMD',w.status());expect_row(w,'Chamfer 1');row(w,'Chamfer 1');pfields(w);enter(w,1,1);stage(w,'first')
        row(w,'Box 2');pfields(w);enter(w,6,-15);stage(w,'recovered')
        row(w,'Box 2');enter(w,4,24);enter(w,6,15);stage(w,'missing')
        row(w,'Box 2');enter(w,4,6);stage(w,'restored')
if __name__=='__main__':wrap(run)

