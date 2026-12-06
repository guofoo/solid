from mw import *
import shutil,sys
def go(src,tag):
    p=WORK/(tag+'.solid'); shutil.copy(Path(__file__).parent/src,p)
    with opened(p,tag) as w:
        w.settled(); w.pressp('Row 5'); w.settled()
        w.until('final',lambda:'Checking' not in (w.status() or ''))
        print('TOUCH',tag,'|',[b for b in w.buttons() if b.startswith('Row 5')],'|',w.status()[:200],'|',[l.strip()[:140] for l in w.ui().splitlines() if 'mm3"' in l or 'approximate' in l or 'mm2' in l],flush=True)
        w.key('Escape')
go(sys.argv[1],sys.argv[2])
