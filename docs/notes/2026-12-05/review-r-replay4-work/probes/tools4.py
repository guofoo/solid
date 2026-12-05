"""Review R fourth read: every tool pressed with Row 5 selected, as early as the tree allows, and after the final answer."""
from merge2 import *
TOOLS={'fillet':'Fillet','chamfer':'Chamfer','shell':'Shell','hole':'Hole','mirror':'Mirror','linear':'Linear Pattern','circular':'Circular Pattern','cut':'Extrude Cut','plane':'Plane','sketchface':'Sketch on Face','measure':'Measure','section':'Section','draft':'Draft'}
def go(key, when, n):
    tool=TOOLS[key]; tag=f't4-{key}-{when}-{n}'
    with opened(start(tag),tag) as w:
        if when=='early':
            w.until('the row in the tree',lambda:any(b.startswith('Row 5') for b in w.buttons()))
        else:
            w.settled()
        w.pressp('Row 5')
        if when=='final': w.until('row words',lambda:'Row 5' in (w.status() or '') and 'Checking' not in (w.status() or '')); w.settled()
        sel=w.status(); w.press(tool)
        seen=[w.status()]
        if tool=='Mirror':
            w.until('Right plane offered',lambda:'Right plane' in w.buttons()); seen.append(w.status()); w.press('Right plane')
        for k in range(120):
            st=w.status()
            if st not in seen: seen.append(st)
        w.settled(); fin=w.status(); dirty='*' in w.title()
        made=[b for b in w.buttons() if re.match(r'(Fillet|Chamfer|Shell|Hole|Mirror|Linear Pattern|Circular Pattern|Extrude Cut|Plane|Sketch) \d',b) and not b.startswith('Hole 3')]
        m=re.search(r'(about )?([0-9.]+) mm3" 1083',w.ui()); vol=(m[1] or '')+m[2] if m else None
        w.key('Escape'); after=w.status()
        if dirty: d=saved(w); names=[i['name'] for i in d['items'][5:]]
        else: names='no change'
        print(f'T4 {key} {when} {n} | sel: {sel[:40]} | seen: {[s[:70] for s in seen]} | final: {fin[:160]} | made {made} | vol {vol} | after Esc: {after[:60]} | saved {names}',flush=True)
if __name__=='__main__':
    keys=sys.argv[3:] or list(TOOLS)
    for k in keys:
        for n in range(1,int(sys.argv[2])+1): wrap(go,k,sys.argv[1],n)
