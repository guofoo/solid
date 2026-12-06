from mw import *
import shutil,sys
f=sys.argv[1]
for n in range(int(sys.argv[2])):
    tag=f'ns-{n}'; p=WORK/(tag+'.solid'); WORK.mkdir(parents=True,exist_ok=True); shutil.copy(f,p)
    with opened(p,tag) as w:
        before=[w.status()]; t0=[b for b in w.buttons() if b.startswith('Feature 2')]
        w.pressp('Feature 2'); seen=[]
        for k in range(60):
            s=w.status()
            if s not in seen: seen.append(s)
        w.settled(); 
        try: w.until('settles',lambda:'(checking)' not in ' '.join(w.buttons()))
        except AssertionError: pass
        for k in range(20):
            s=w.status()
            if s not in seen: seen.append(s)
        sel=[l.strip()[:80] for l in w.ui().splitlines() if 'Feature 2' in l and 'button' in l]
        print('NS',n,'| before',before,t0,'| seen',[ (s or '')[:90] for s in seen],'| row',sel,flush=True); w.key('Escape')
