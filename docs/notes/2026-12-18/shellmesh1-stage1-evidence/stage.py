from anatomy import *
def gap(m):
 ts=tri(m);edges=collections.Counter()
 for tr in ts:
  for l,q in zip(tr,tr[1:]+tr[:1]):edges[(tuple(l),tuple(q))]+=1
 return sum(max(0,n-edges[(q,l)]) for (l,q),n in edges.items())
def vstats(m):
 ts=tri(m);legs=[(sub(y,x),sub(z,x)) for x,y,z in ts]
 return math.fsum(dot(t[0],cross(*l))/6 for t,l in zip(ts,legs)),math.fsum(math.hypot(*cross(*l))/2 for l in legs)
def details(n,m,k):
 path='tmp.in';save(path,m['stock'],m['tool'],m['inner'] if k=='d' else None)
 cuts=[]; reports=[]
 for name,x in steps(path):
  if name=='before':cuts.append({})
  cuts[-1][name]=x
 for j,g in enumerate(cuts,1):
  rep=g['report'];vals=re.findall(r'(\w+): (\d+)',rep)
  s=dict((x,int(y)) for x,y in vals)
  v,a=vstats(g['out'])
  moves=[]
  for l,r in [('join','weld'),('weld','sliver'),('sliver','out')]:
   x,y=vstats(g[l]);z,w=vstats(g[r])
   moves.extend([z-x,w-y])
  reports.append([n,k,j,gap(g['out']),s['label_conflicts'],s['lone_walls'],s['joined_open'],s['refused'],s['aliases'],s['degenerate_walls'],v,a]+moves)
 return cuts,reports
if __name__=='__main__':
 f=open('cuts.tsv','w')
 tsv(f,'case','phase','cut','unmatched','conflicts','lone','joinedOpen','refused','aliases','degenerate','V','A','weld_dV','weld_dA','sliver_dV','sliver_dA','finish_dV','finish_dA')
 total=0
 for n,d in cases():
  m=d['false']
  for k in 'cd':
   cuts,rows=details(n,m,k)
   if cuts[-1]['out'][:2]!=m['inner' if k=='c' else 'raw'][:2]:print('mismatch',n,k)
   for row in rows:tsv(f,*row)
   total+=len(rows)
 print(total)
