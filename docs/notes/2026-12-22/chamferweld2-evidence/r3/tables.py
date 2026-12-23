from summarize import *
from decimal import Decimal
free=full('free');old=full('old');skin=full('skin');area=full('area')
assert len(a)==len(b)==len(free)==3268
assert len(old)==len(skin)==len(area)==1942
stats()
def red(r):return len(r)>3 and r[11]=='false'
def price_bad(k,r):
 if r[0]=='failed':return False
 cap={'size_2000mm -0.00005':100,'scalelong -0.000049960937499982094':0.1,'scalehuge 0.000045':1000,'circular -0.00001':100,'pattern_mirror -0.00001':100}.get(k.rsplit(' ',1)[0])
 return cap!=None and float(r[10])>cap
counts=collections.Counter()
rat=[]
with (s/'grid3.tsv').open('w') as f,(s/'takeouts3.tsv').open('w') as fo:
 print('set\tcase\tDS\toutside\tidentical\troute\tall_held\tbefore_held\tsentence',*[p+label for p in ['V','A','C'] for label in ['_hand','_shown_input','_doubt','_step','_miss','_doubt_over_miss','_before','_step_before','_without_weld','_rise_from_weld','_rise_over_uncovered']],sep='\t',file=f)
 print('case\told_measure_miss\tskin_step\tnew_step\tprice_red\tarea_miss\twithout_charge_miss',file=fo)
 for k,r in b.items():
  ref=a[k];dsname=ds.get(k[:-4]+'built' if k.endswith('open') else k,('',{}))[1].get('case','-')
  assert r[0]==ref[0] and not red(r) and r[-1]==ref[-1]
  if outside(k):assert r==ref,k
  if k.endswith('open'):assert r==b[k[:-4]+('new' if item(k)=='old' else 'built')]
  if len(r)>2:
   assert all(r[j]==ref[j] for j in (1,2,4,5,7,8))
   if not red(ref):assert all(step(x)<=step(y) for x,y in zip(errors(r),errors(ref))),k
  take=[red(old[k]),skin[k][10] if len(skin[k])>2 else '-',r[10] if len(r)>2 else '-',price_bad(k,skin[k]),red(area[k])] if k in old else ['-']*5
  print(k,*take,red(free[k]),sep='\t',file=fo)
  head=[item(k),k,dsname,outside(k),r==ref,r[0],r[11] if len(r)>2 else '-',ref[11] if len(r)>2 else '-',r[-1]]
  fields=[]
  if len(r)>2:
   for j in range(3):
    cost=errors(r)[j];miss=misses(r)[j];normal=errors(free[k])[j];rise=cost-normal;rest=max(0,miss-normal)
    base=errors(ref)[j]
    q=ratio(rise,rest)
    if rest>0:
     assert q>=1,(k,j,q)
     rat.append((j,q,k,miss,cost,rise))
    if step(cost)<step(base):counts['finer'+str(j)]+=1
    if step(cost)>step(base):counts['coarser'+str(j)]+=1
    fields.extend([r[1+j*3],r[2+j*3],cost,step(cost),miss,ratio(cost,miss) or '-',base,step(base),normal,rise,q or '-'])
  else:fields=['-']*33
  print(*head,*fields,file=f,sep='\t')
for j in range(3):
 subset=[x for x in rat if x[0]==j]
 print(j,len(subset),min(subset),max(subset),'price',max((x[4]/x[3],x[2]) for x in subset))
print(counts)
for label,t in [('free',free),('old',old),('skin',skin),('area',area)]:
 print(label,sum(red(r) for r in t.values()),sum(price_bad(k,r) for k,r in t.items()),[k for k,r in t.items() if red(r) or price_bad(k,r)][:2])
