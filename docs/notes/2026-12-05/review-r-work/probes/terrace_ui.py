from terraces import *
def run():
    t='terrace-command';p=blank(t)
    with opened(p,t) as w:
        primitive(w,'Box','Box 1',(80,20,30),(0,10,0))
        primitive(w,'Box','Box 2',(8,4,8),(-10,20,-6))
        combine(w,'Cut','Box 1','Box 2','Cut 1');w.key('Escape');w.press('Top');w.press('Fit');point(w,0,0,(80,20,30));print('PICK FACE',w.status())
        w.press('Sketch on Face');print('SKETCH',w.status(),w.texts('Point','plane','grid','origin')[-6:])
        w.press('Point');point(w,-10,6,(80,20,30));print('POINT',w.status(),w.texts('point','mm')[-8:]);w.press('Finish Sketch')
        d=saved(w);sk=next(j for j in d['items'] if 'sketch' in j);print('SKETCH DATA',sk['sketch'].get('points'),sk['sketch'].get('support'),sk.get('position'))
        row(w,sk['name']);w.press('Hole');expect_row(w,'Hole 1');row(w,'Hole 1');pfields(w);enter(w,1,4);enter(w,2,6);print('DRILL',show(w,'Hole 1'));saved(w)
        shutil.copy(p,WORK/'terrace-command-seed.solid')
        w.key('Escape');w.press('Linear Pattern');row(w,'Hole 1');typ(w,1,'2');typ(w,0,'20');w.press('Apply');expect_row(w,'Linear Pattern 1');print('PATTERN',show(w,'Linear Pattern 1'),w.texts('inside','volume','nothing'));saved(w);snapframe(w,t)
    for ref in ('terrace-command-seed','terrace-command'):
        f=WORK/(ref+'.stl');r=subprocess.run([APP,'--export-stl',f,WORK/(ref+'.solid')],env=w.env,timeout=HANG,capture_output=True,text=True);print('CLI',ref,r.returncode,r.stdout,r.stderr);r.check_returncode();tris=triangles(f)
        for x in (-10,10):print('REAL RAY',ref,x,sections(tris,1,(x+.01,-6+.02)))
if __name__=='__main__':wrap(run)

