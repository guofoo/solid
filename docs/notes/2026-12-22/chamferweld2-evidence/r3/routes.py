from read import *
d=data('previous')
groups={}
for k,(r,_) in d.items():
 if not k.endswith(' built'):continue
 n,gap=k[:-6].rsplit(' ',1)
 groups.setdefault(n,[]).append((float(gap),r[0][0]))
masks=collections.defaultdict(list)
for n,r in groups.items():masks[tuple(sorted(r))].append(n)
for m,n in masks.items():print(''.join(r[1] for r in m),' '.join(n)[:110])
