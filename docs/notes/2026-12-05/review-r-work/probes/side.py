from draft import *
import math
def multipoint(count,spacing):
    d=json.loads((ROOT/'docs/notes/2026-12-03/review-l-probes/win/face-line.solid').read_text())
    sk,stock=d['items'];sk['sketch'].update(next_ids=[3,1,1],points=[dict(id=1,at=[-14.,5.]),dict(id=2,at=[-4.,-5.])],curves=[],constraints=[],outlines=[])
    h=item(3,'Hole 1',hole=dict(source=2,diameter=4.,depth=None,sketch=1,**{'from':'front'}))
    row=item(4,'Linear Pattern 1',pattern=dict(source=3,type='linear',whole_body=False,axis='x',count=count,spacing=spacing))
    return [sk,stock,h,row]
def run():
    for n,step in ((3,14),(4,14),(3,20)):
        tag=f'multi-{n}-{step}';p=fixture(tag,multipoint(n,step))
        with opened(p,tag) as w:
            w.settled();w.pressp('Linear Pattern 1');print('VOLUME',tag,w.exact());print('FINAL',snap(w,'Linear Pattern 1'),w.texts('copies','lands','holes','nothing'))
            w.press('Top');w.press('Fit');w.rc('grab',f'out={WORK}/{tag}.png');d=w.save()
    # One more route into the same defect: build it from the existing point Hole using the form.
    tag='multi-ui';p=fixture(tag,multipoint(3,14)[:-1])
    with opened(p,tag) as w:
        w.pressp('Hole 1');print('SEED',w.exact());w.key('Escape');w.press('Linear Pattern');w.pressp('Hole 1');print('FORM',fields(w.ui()),w.texts('count','spacing'))
        ff=fields(w.ui());idx=next(i for i,(_,v) in enumerate(ff) if v=='')
        typ(w,idx,'14'); w.press('Apply');print('APPLY',w.status())
        w.until('pattern built or refusal',lambda:any(b.startswith('Linear Pattern 1') for b in w.buttons()) or any(x in (w.status() or '') for x in ['cannot','could not','makes nothing']))
        w.pressp('Linear Pattern 1');print('UI FINAL',w.exact(),snap(w,'Linear Pattern 1'),w.texts('copies','lands','holes','nothing'));w.save()
if __name__=='__main__':run()

