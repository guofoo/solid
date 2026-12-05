"""Review R replay, step 1: R0's parts (copies of the archived ones) on the new head: count, words, volume; saved; reopened; STEP."""
import sys, json
from design import *
from skew import show
import roundtrip
ARCH=Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/parts')
HAND={'roundseat-cbore-alone':28130.3005,'roundseat-cbore-circ4':27698.2002,'roundseat-cbore-liny':27986.2671,'roundseat-csink-alone':28274.3341-103.2438,'roundseat-csink-circ4':27861.3587}
def run(name):
    p=WORK/(name+'.solid'); shutil.copy(ARCH/(name+'.solid'),p)
    row=json.loads(p.read_text())['items'][-1]['name']
    with opened(p,name) as w:
        w.settled(); val,about,status=show(w,row)
        rows=[b for b in w.buttons() if b.startswith(row)]
        props=w.texts('holes cut','left out','copy')[:4]
        print('R0',name,'hand',round(HAND[name],3),'window',('about ' if about else '')+val,'row',rows,'|',status,'|',props,flush=True)
        w.save()
    a=p.read_bytes(); q=WORK/(name+'-reopen.solid'); shutil.copy(p,q)
    with opened(q,name+'-reopen') as w:
        w.settled(); val2,about2,st2=show(w,row); w.save()
    print('REOPEN',name,('about ' if about2 else '')+val2,'same bytes',q.read_bytes()==a,flush=True)
if __name__=='__main__':
    for n in sys.argv[1:]:
        wrap(run,n); wrap(roundtrip.run,n)
