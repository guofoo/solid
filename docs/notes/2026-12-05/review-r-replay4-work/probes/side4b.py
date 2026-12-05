"""Review R fourth read: one step to the side while a command waits for the row's body."""
from merge2 import *
from draft import fields, typ
def spacing(w, value):
    f=fields(w.ui()); i=next(i for i,(_,v) in enumerate(f) if v=='20'); typ(w,i,value); w.key('ReturnKey')
def row(d,name):
    return next((i for i in d['items'] if i['name']==name),None)
def case(kind, n):
    tag=f's4b-{kind}-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.settled()
        spacing(w,'21'); seen=[w.status()]
        if kind=='edit-chamfer':
            w.press('Chamfer'); seen.append(w.status())
        elif kind=='edit-chamfer-undo':
            w.press('Chamfer'); seen.append(w.status()); w.press('Undo'); seen.append(w.status())
        elif kind=='edit-circ-save':
            w.press('Circular Pattern'); seen.append(w.status()); w.press('Save'); seen.append(w.status())
            early=w.path.read_bytes()
        elif kind=='two-commands':
            w.press('Circular Pattern'); seen.append(w.status()); w.press('Linear Pattern'); seen.append(w.status())
        for k in range(100):
            st=w.status()
            if st not in seen: seen.append(st)
        w.settled(); early_fin=w.status()
        try: w.until('no Building',lambda:'Building' not in (w.status() or ''))
        except AssertionError: pass
        w.settled(); fin=w.status(); title=w.title()
        seen.append('SETTLED:'+early_fin[:60])
        made=[b for b in w.buttons() if re.match(r'(Chamfer|Circular Pattern|Linear Pattern) \d',b) or b.startswith('Row 5')]
        m=re.search(r'(about )?([0-9.]+) mm3" 1083',w.ui()); vol=(m[1] or '')+m[2] if m else None
        w.key('Escape')
        extra=''
        if kind=='edit-circ-save':
            import json
            e=json.loads(early); extra=f'| early save: Row 5 spacing {row(e,"Row 5")["pattern"]["spacing"]}, items {[i["name"] for i in e["items"][5:]]}'
        d=saved(w)
        print(f'S4B {kind} {n} | seen {[s[:70] for s in seen]} | final {fin[:150]} | rows {made} | vol {vol} | title {title} | saved: Row 5 spacing {row(d,"Row 5")["pattern"]["spacing"]}, items {[i["name"] for i in d["items"][5:]]} {extra}',flush=True)
if __name__=='__main__':
    for k in sys.argv[2:]:
        for n in range(1,int(sys.argv[1])+1): wrap(case,k,n)
