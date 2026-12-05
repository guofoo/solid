from design import *
from skew import show
def test(which):
    tag='sheave-measure-'+str(which);p=WORK/(tag+'.solid');shutil.copy(ROOT/'docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid',p)
    with opened(p,tag) as w:
        print('SOURCE',show(w,'Hole 3'));w.key('Escape');w.press('Top' if which==2 else 'Front');w.press('Fit');w.press('Measure')
        uv=(23.,1.65) if which==2 else (21.83323,-1.16668)
        point(w,*uv,(30,80,80),(15,0));print('RIM',which,w.status(),w.texts('Pick','edge','rim','axis','mm')[-12:]);snapframe(w,tag+'-rim')
        w.press('Right');w.press('Fit');point(w,-7,8,(30,80,80),(0,0));print('DISTANCE',which,w.status(),w.texts('distance','axis','nearest','edge','centre','Hole')[-15:]);snapframe(w,tag+'-distance')
        w.press('Select');print('EXIT',w.status())
if __name__=='__main__':
    for i in (2,3):wrap(test,i)

