"""Review R fifth read, one step to the side of finding 3: Save while two builds wait; Save then Undo at once."""
from merge2 import *
from draft import fields, typ
import json
def spacing(w, old, value):
    f=fields(w.ui()); i=next(i for i,(_,v) in enumerate(f) if v==old); typ(w,i,value); w.key('ReturnKey')
def go(case, n):
    tag=f'side5-{case}-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.settled()
        if case=='two-builds':
            spacing(w,'20','21'); spacing(w,'21','22'); w.press('Save')
        elif case=='save-undo':
            spacing(w,'20','21'); w.press('Save'); w.press('Undo')
        elif case=='save-undo-settled':
            spacing(w,'20','21'); w.settled(); w.press('Save'); w.press('Undo')
        seen=[]
        for k in range(120):
            st=w.status()
            if st not in seen: seen.append(st)
        w.settled()
        try: w.until('no Building',lambda:'Building' not in (w.status() or '') and 'Saving' not in (w.status() or ''))
        except AssertionError: pass
        for k in range(30):
            st=w.status()
            if st not in seen: seen.append(st)
        fin=w.status(); title=w.title(); fl=[v for _,v in fields(w.ui())][:4]
        disk=json.loads(w.path.read_text())['items'][4]['pattern']['spacing']
        rows=[b for b in w.buttons() if b.startswith('Row 5')]
        w.key('Escape')
        print(f'SIDE5 {case} {n} | seen {[s[:110] for s in seen]} | final {fin[:160]} | title {title} | fields {fl} | rows {rows} | on disk spacing {disk}',flush=True)
if __name__=='__main__':
    for c in sys.argv[2:]:
        for n in range(1,int(sys.argv[1])+1): wrap(go,c,n)
