"""Review R replay, step 6: reopen-and-save and STEP round trips on the new head, and two parts of this round."""
import sys, json
from part4 import *
from skew import show
import roundtrip, stepvol
ARCH=Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/parts')
HAND={'three-deep':63396.814,'through-stepped':71497.345,'round-face-circular4':27564.698,'three-points-one-off':22994.690,'cbore-overlap-5':17768.487,'seat-over-fillet':17813.252,'multi-3-14':22743.363,'partial-author':None}
from step3 import union2
case('close-r5-1e-4-lin',[box(1,'Plate',300,100,300,(0,0,0)),H(2,1,(0,50,0),10.,None),lin(3,2,1e-4,2)],9e6-100*pi*25,'1 of 2')
from math import degrees, asin
case('close-r5-1e-4-circ',[box(1,'Plate',300,100,300,(0,0,0)),H(2,1,(0,50,0),10.,None),circ(3,2,(-100.,0.,0.),degrees(2*asin(1e-4/200)),2)],9e6-100*pi*25,'1 of 2')
def reopen(name,fresh=False):
    if fresh: run(name)
    else: shutil.copy(ARCH/(name+'.solid'),WORK/(name+'.solid'))
    p=WORK/(name+'.solid'); row=json.loads(p.read_text())['items'][-1]['name']; a=p.read_bytes()
    with opened(p,name+'-open') as w:
        w.settled(); val,about,st=show(w,row); rows=[b for b in w.buttons() if b.startswith(row)]; w.save()
    b=p.read_bytes()
    print('REOPEN',name,'hand',HAND.get(name),'window',('about ' if about else '')+val,rows,'same bytes',a==b,'|',st,flush=True)
if __name__=='__main__':
    for n in sys.argv[1:]:
        fresh=n.startswith('close-')
        wrap(reopen,n,fresh); wrap(roundtrip.run,n); wrap(stepvol.run,n)
