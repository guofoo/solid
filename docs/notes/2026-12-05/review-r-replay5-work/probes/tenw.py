from mw import *
import shutil,sys,re
from ten import PARTS, doc
SRC=Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/ten')
def go(k):
    x0,s,n,ops=PARTS[k]; _,last=doc(x0,s,n,ops)
    p=WORK/(k+'.solid'); shutil.copy(SRC/(k+'-src.solid'),p)
    with opened(p,k) as w:
        w.settled(); w.pressp(last); w.settled()
        def done():
            t=w.ui(); s=w.status() or ''
            if 'Checking' in s or 'Building' in s or 'checking' in t or 'rechecking' in t: return None
            m=re.search(r'"[^"]*?(about )?([0-9.]+) mm3"',t)
            return m.group(0) if m else None
        vol=w.until('final volume',done)
        st=(w.status() or '').replace('(under 0.0005 mm3, measured with the drill that cuts)','(...)')
        lab=[b for b in w.buttons() if b.startswith(last)]
        print('TEN',k,'|',lab,'|',vol,'|',st[:900],flush=True); print('   UI',[l.strip()[:120] for l in w.ui().splitlines() if 'mm3' in l or 'approx' in l or '±' in l],flush=True)
        w.key('Escape')
if __name__=="__main__":
  for k in (sys.argv[1:] or PARTS):
    try: go(k)
    except Exception as e: print('TEN',k,'ERROR',repr(e)[:300],flush=True)
