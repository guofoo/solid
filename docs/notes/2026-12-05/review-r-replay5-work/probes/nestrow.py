from mw import *
import shutil,sys
for f in sys.argv[1:]:
    tag='nr-'+Path(f).stem; p=WORK/(tag+'.solid'); WORK.mkdir(parents=True,exist_ok=True); shutil.copy(f,p)
    with opened(p,tag) as w:
        w.settled(); lab=w.pressp('Feature 2'); w.settled()
        try: w.until('settles',lambda:'(checking)' not in ' '.join(w.buttons()))
        except AssertionError: pass
        print('NR',tag,[b for b in w.buttons() if b.startswith('Feature')],'|',w.status(),'|',w.volume(),flush=True); w.key('Escape')
