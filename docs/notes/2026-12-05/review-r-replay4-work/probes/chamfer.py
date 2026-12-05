"""Review R third read: Chamfer pressed with a failed Hole row selected, at once and after the final answer."""
from merge2 import *
def chamfer(when, n):
    tag=f'chamfer-{when}-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5')
        if when=='final': w.until('row words',lambda:'Row 5' in (w.status() or '') and 'Checking' not in (w.status() or '')); w.settled()
        sel=w.status(); w.press('Chamfer'); seen=[]
        for k in range(100):
            st=w.status()
            if st not in seen: seen.append(st)
        w.settled(); fin=w.status(); dirty='*' in w.title()
        rows=[b for b in w.buttons() if b.startswith('Chamfer ')]
        m=re.search(r'(about )?([0-9.]+) mm3" 1083',w.ui()); vol=(m[1] or '')+m[2] if m else None
        w.key('Escape')
        if dirty: d=saved(w); names=[i['name'] for i in d['items']]
        else: names='not saved (no change)'
        print(f'CH {when} {n} | selected: {sel[:50]} | seen: {[s[:60] for s in seen]} | final: {fin[:120]} | rows {rows} | vol {vol} | dirty {dirty} | items {names}',flush=True)
if __name__=='__main__':
    for n in range(1,int(sys.argv[2])+1): wrap(chamfer,sys.argv[1],n)
