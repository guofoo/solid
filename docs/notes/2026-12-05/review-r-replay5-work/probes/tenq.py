from tenw import *
import tenw
import sys
Q={a.split(':')[0]:a.split(':')[1] for a in sys.argv[1:]}
def goq(k,last):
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
        print('TENQ',k,'|',[b for b in w.buttons() if b.startswith(last) or b.startswith('Pair')],'|',vol,'|',st[:900],flush=True)
        w.key('Escape')
for k,l in Q.items():
    try: goq(k,l)
    except Exception as e: print('TENQ',k,'ERROR',repr(e)[:300],flush=True)
