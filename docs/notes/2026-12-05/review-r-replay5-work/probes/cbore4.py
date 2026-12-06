from mw import *
import shutil,sys
def go():
    p=WORK/'cbore-linmir.solid'; shutil.copy(Path(__file__).parent/'cbore-linmir-src.solid',p)
    with opened(p,'cbore-linmir') as w:
        w.settled()
        for row in ('Row 5','Linear Pattern 1','Mirror 1'):
            w.pressp(row); w.settled(); w.until('words',lambda:'Checking' not in (w.status() or ''))
            print('ROW',row,'|',[b for b in w.buttons() if b.startswith(row)],'|',w.status(),'|',[l.strip()[:120] for l in w.ui().splitlines() if 'mm3"' in l or 'approximate' in l],flush=True)
        w.key('Escape')
go()
