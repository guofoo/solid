"""Review R fifth read: Circular Pattern pressed while the row's body is building; what is shown and asked, then a step to the side."""
from merge2 import *
import json
from draft import fields, typ
def spacing(w, value):
    f=fields(w.ui()); i=next(i for i,(_,v) in enumerate(f) if v=='20'); typ(w,i,value); w.key('ReturnKey')
AX=('X axis','Y axis','Z axis')
def go(side, n):
    tag=f'cpw-{side}-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.settled(); spacing(w,'21')
        w.press('Circular Pattern'); seen=[]; asked=None
        for k in range(60):
            st=w.status(); b=w.buttons()
            ax=[x for x in b if x in AX or x.startswith('Choose axis')]
            entry=(st, tuple(ax))
            if entry not in seen: seen.append(entry)
            if any(x in b for x in AX): asked=k; break
        if side=='escape': w.key('Escape')
        elif side=='tool': w.press('Linear Pattern')
        elif side=='undo': w.press('Undo')
        elif side=='tree': w.pressp('Block')
        elif side=='save': w.press('Save')
        elif side=='answer': w.press('Y axis')
        after=[]
        for k in range(80):
            st=w.status()
            if st not in after: after.append(st)
        try: w.until('no Building',lambda:'Building' not in (w.status() or ''))
        except AssertionError: pass
        w.settled(); fin=w.status(); title=w.title()
        rows=[b for b in w.buttons() if re.match(r'(Circular Pattern|Linear Pattern) \d',b)]
        disk=json.loads(w.path.read_text()); dnames=[i['name'] for i in disk['items'][5:]]
        w.key('Escape')
        print(f'CPW {side} {n} | before: {[(s[:90],a) for s,a in seen]} | asked at poll {asked} | after: {[s[:90] for s in after]} | final: {fin[:120]} | rows {rows} | title {title} | on disk {dnames} spacing {disk["items"][4]["pattern"]["spacing"]}',flush=True)
if __name__=='__main__':
    import json
    for s in sys.argv[2:]:
        for n in range(1,int(sys.argv[1])+1): wrap(go,s,n)
