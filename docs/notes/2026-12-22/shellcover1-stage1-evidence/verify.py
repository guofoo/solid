from boundcompare import *
from comparisons import *
before=join()
bb=readbounds()
for rows,local,guard in [(before,'local','guard'),(bb,'localbounds','guardbounds')]:
 a=load(local);b=load(guard)
 assert len(a)==len(b)==len(rows)
 for k,r in rows.items():
  if blocked(r)=='shut':assert b[k][0]=='refused' and 'still covered' in b[k][1],(k,b[k])
  else:assert b[k][0]==r[0] and blocked(r)==blocked(b[k]),(k,b[k],r)
  if blocked(r)=='clear':assert blocked(a[k])=='clear'
  if k[0] in ('post','small','big') and blocked(r)=='shut':
   assert blocked(a[k])=='clear'
   v,w,m=hand(k[0],k[1],float(k[2]))
   assert abs(float(a[k][3])-v)<=float(a[k][4]) and abs(float(a[k][5])-w)<=float(a[k][6])
 print('verified',len(rows),'paired rows',local,guard)
 diff(rows,b,guard)
for t in ['base','local','guard','brackets','localbounds','guardbounds']:
 with open(t+'.tsv') as f:
  rr=[l.strip().split('\t') for l in f]
  assert all(len(v)==len(rr[0]) for v in rr)
  print(t,len(rr)-1,collections.Counter(r[8] for r in rr[1:]))
assert Path('trace.log').read_text()==Path('trace4.log').read_text()
