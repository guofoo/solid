"""Review R third read: two rows whose words are the same, both failed: is each row's sentence said?"""
from merge2 import *
import re
SRC2=Path(__file__).parent/'tworows-src.solid'
def sents(t): return [x.strip() for x in re.split(r'(?<=[.!?])\s+',t or '')]
def go():
    p=WORK/'tworows.solid'; shutil.copy(SRC2,p)
    with opened(p,'tworows') as w:
        seen=[]
        for k in range(200):
            st=w.status()
            if st not in seen: seen.append(st); print('OPEN',st,flush=True)
        w.settled(); print('SETTLED',w.status(),flush=True)
        print('ROWS',[b for b in w.buttons() if b.startswith('Row')],flush=True)
        w.pressp('Row 7'); w.settled(); w.until('words',lambda:'Checking' not in (w.status() or '')); print('ROW7',w.status(),flush=True)
        w.press('Circular Pattern'); seen=[]
        for k in range(150):
            st=w.status()
            if st not in seen: seen.append(st); print('CIRC',st[:80],'...',st[-300:],flush=True)
        w.settled(); st=w.status(); print('CIRC FULL', st, flush=True)
        w.key('Escape')
wrap(go)
