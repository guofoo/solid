"""Review R fourth read: a second command on the row the first made; whose receipt the settled status begins with."""
from merge2 import *
def cmd(w,tool):
    w.press(tool)
    if tool=='Mirror': w.until('Right plane offered',lambda:'Right plane' in w.buttons()); w.press('Right plane')
def go(first, second, when, n):
    tag=f'chain-{first[:3]}-{second[:3]}-{when}-{n}'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); cmd(w,first)
        w.until('made',lambda:'Building' not in (w.status() or '')); w.settled()
        made1=[b for b in w.buttons() if re.match(r'(Mirror|Linear Pattern|Circular Pattern) 1',b)][0].split(' (')[0]
        w.key('Escape'); w.pressp(made1)
        if when=='final': w.settled(); w.until('words',lambda:made1 in (w.status() or '') and 'Checking' not in (w.status() or ''))
        cmd(w,second); seen=[]
        for k in range(150):
            st=w.status()
            if st not in seen: seen.append(st)
        w.settled(); fin=w.status()
        rows=[b for b in w.buttons() if re.match(r'(Mirror|Linear Pattern|Circular Pattern) \d',b)]
        m=re.search(r'(about )?([0-9.]+) mm3" 1083',w.ui()); vol=(m[1] or '')+m[2] if m else None
        w.key('Escape'); d=saved(w)
        print(f'CHAIN {first}>{second} {when} {n} | seen {[s[:50] for s in seen]} | settled begins: {fin[:110]} | rows {rows} | vol {vol} | saved {[i["name"] for i in d["items"][5:]]}',flush=True)
if __name__=='__main__':
    pairs=[('Circular Pattern','Linear Pattern'),('Linear Pattern','Mirror'),('Mirror','Linear Pattern')]
    for a,b in pairs:
        for when in ('quick','final'):
            for n in (1,2): wrap(go,a,b,when,n)
