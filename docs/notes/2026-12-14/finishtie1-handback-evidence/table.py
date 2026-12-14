import re,sys
cur=None
rows=[]
for line in open('strips.txt'):
    if line.startswith('=='):
        cur=[line.strip(), []]; rows.append(cur)
    else:
        d=dict(re.findall(r'(\w+)=(Some\("[^"]*"\)|\S+)',line))
        d['taken']='TAKEN' in line
        cur[1].append(d)
for head,ss in rows:
    least=min(float(s['width'])/float(s['need']) for s in ss)
    tied=[s for s in ss if float(s['width'])-float(s['need'])*least<=1e-9]
    names=sorted(set(s['name'] for s in tied))
    dw=max(float(s['width']) for s in tied)-min(float(s['width']) for s in tied)
    dr=max(float(s['ratio']) for s in tied)-min(float(s['ratio']) for s in tied)
    taken=[s for s in ss if s['taken']][0]
    print(head.replace('== ',''))
    print(f"   strips {len(ss)}, within 1e-9 of least {len(tied)}, edges among them {names}; width spread {dw:.3e}, ratio spread {dr:.3e}; main took edge {taken['edge']} {taken['name']}")
