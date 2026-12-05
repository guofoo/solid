from dirty_recent import select_recent
from design import *
from skew import show
def run(exit):
    tag='pending-switch-'+exit
    seed=ROOT/'docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid';a=WORK/(tag+'-a.solid');shutil.copy(seed,a)
    d=json.loads(seed.read_text());d['items'].append(box(155,'Destination',at=(100.,10.,0.)));b=fixture(tag+'-b',d['items'])
    if exit.startswith('recent'):
        with opened(b,tag+'-register') as w:pass
    with opened(a,tag+'-source') as w:
        w.key('Escape');w.press('Circular Pattern');row(w,'Hole 3');typ(w,1,'4');w.press('Apply')
        print('BUSY',tag,w.status(),[s for s in w.buttons() if s.startswith('Circular Pattern ')],w.texts('building','updating')[:3])
        if exit.startswith('recent'):
            select_recent(w,b)
            def decision():
                st=w.status() or '';return 'warned' if 'unsaved changes' in st else ('switched' if b.name in w.title() else None)
            o=w.until('open or unsaved change confirmation',decision);print('TARGET',tag,o,w.title(),w.status())
            if o=='warned':
                w.key('Escape');w.save();select_recent(w,b);w.until('opened B after preserving A edit',lambda:b.name in w.title())
            w.path=b;w.until('destination marker present',lambda:'Destination' in w.buttons())
            w.press('Delete');print('TARGET DELETE',tag,w.status());dg=saved(w)
            print('SOURCE END',tag,[i['name'] for i in json.loads(a.read_text())['items']][-3:]);print('DEST END',tag,[i['name'] for i in dg['items']][-3:])
            print('DEST HEAVY',show(w,'Hole 3'));dg=w.save();print('DEST FINAL',tag,[i['name'] for i in dg['items']][-3:])
        else:
            if exit=='row':row(w,'Sketch 1')
            elif exit=='command':w.press('Plane')
            elif exit=='escape':w.key('Escape')
            else:w.press('Undo')
            print('EXIT',tag,four(w,tag+'-exit'))
            # As reported by the original visit5 reviewer, a feature already accepted by Apply may finish.
            w.press('Delete');print('DELETE',tag,w.status(),[s for s in w.buttons() if s.startswith('Delete ')])
            if any(b.startswith('Delete ') for b in w.buttons()) and 'Cancel' in w.buttons():w.press('Cancel')
            w.settled();dg=w.save();print('END',tag,[i['name'] for i in dg['items']][-5:])
if __name__=='__main__':
    for ex in ('recent1','escape','row','command','undo','recent2'):wrap(run,ex)

