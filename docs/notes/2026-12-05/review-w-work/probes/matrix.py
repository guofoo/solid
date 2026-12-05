from pathlib import Path
import json,sys,collections,math
o=Path(__file__).resolve().parents[1]
t=json.loads((o/'truth.json').read_text())
facts={}; displayed={}; errs={}
for file in ['head-cap','side','side2','side3','import','extra','display','final-display','decision-display','missing-display','extra-display','detail','special-display','special2','special2-display']:
 p=o/(file+'.tsv')
 if not p.exists():continue
 for line in p.read_text().splitlines():
  a=line.split('\t')
  if len(a)<4:continue
  name=Path(a[1]).stem;key=(name,int(a[2])) if a[2].isdigit() else ('',0)
  if a[0]=='RESULT': facts[key]=a
  elif a[0]=='DISPLAY': displayed[key]=a
  elif a[0] in ('ERROR','ERR'):errs[key]=a[3]
def data():
 for name,row in sorted(t.items()):
  for id in sorted({key[1] for key in set(facts)|set(displayed)|set(errs) if key[0]==name}):
   k=(name,id);f=facts.get(k);d=displayed.get(k);e=errs.get(k)
   v=row['vol'];v=v[id-1] if isinstance(v,list) else v
   exact=d[3]=='true' if d else bool(f)
   old=float(d[4]) if d else float(f[3]) if f else None
   new=float(d[5]) if d else float(f[4]) if f else None
   bound=float(d[6]) if d else float(f[5]) if f else None
   raw=float(f[6]) if f else None;rb=float(f[7]) if f else None
   yield name,id,exact,old,new,bound,v,raw,rb,(d[14] if d and not exact else e or ''),f,d
def check(v, val, err):return None if val is None else abs(v-val)<=err
if __name__=='__main__':
 cnt=collections.Counter()
 for n,i,x,k,w,b,v,m,r,msg,f,d in data():
  status=check(v,w,b);q=check(v,m,r)
  cnt['exact' if x else 'approx' if w is not None else 'refused',status]+=1
  if q is False or status is not True or (f and f[14]!='[]') or not x:print(n,i,x,'kernel=',k,'written=',w,'bound=',b,'truth=',v,'raw=',m,'rawbound=',r,'holds=',status, 'rawholds=',q, msg[:60])
 print(cnt)
