from groups import *
from reduce import reps
def gid(n):
 g=group(n);t=float(hand(n)['t'])
 if g=='open' and int(cuts[n,'c'][-1][3]):return 1
 if g in ('open','gross'):return 4 if max(float(v[3]) for v in motion[n,'c'])>=t*.49 else 5
 return {'flip':2,'drift':3,'stockD':6,'sheetD':7,'pass':0}[g]
if __name__=='__main__':
 C=collections.Counter();F=collections.Counter()
 for n in bad:
  j=gid(n);h=hand(n);x=s[n];C[j,bad[n][0]]+=1;F[j,x['r']['vol']>.99*float(h['stock'])]+=1
 print(C,F)
 for j in range(1,8):
  ns=[n for n in bad if gid(n)==j];print(j,len(ns),sorted(ns,key=lambda n:(hand(n)['H'],hand(n)['t']))[:4])
  print('support, gap',collections.Counter((x['c']['gap']>0,x['r']['gap']>0) for n in ns for x in [s[n]]))
 print('right',[(n,s[n]['e']['why']) for n in selected if n not in bad])
 print('ordinary exact',[(n,s[n]['ordinary'][3])for n in bad if s[n]['ordinary'] and s[n]['ordinary'][0]=='true'])
