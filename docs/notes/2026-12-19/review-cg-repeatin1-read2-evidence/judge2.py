import csv,sys,collections
from pathlib import Path
def cells(f):
 data={}
 for t in Path(f).read_text().splitlines():
  if not t.startswith('CELL\t'):continue
  _,lab,ok,v,place,hand,details,why=t.split('\t')
  data[lab]=(ok=='true',float(v),place=='true',float(hand),details,why)
 return data
def compare(a,b):
 common=a.keys() & b.keys()
 lost=[l for l in common if a[l][0] and not b[l][0]]
 moved=[l for l in common if a[l][0] and b[l][0] and (abs(a[l][1]-b[l][1])>1e-5 or a[l][2]!=b[l][2])]
 print('common',len(common),'lost',len(lost),sorted(lost)[:4],'moved',len(moved),sorted(moved)[:4])
def stats(c):
 count=collections.Counter()
 for k,(ok,v,place,hand,detail,why) in c.items():
  count['built' if ok else 'failed']+=1
  if ok and not place:count['place']+=1
  if ok and abs(v-hand)>0.00001:count['volume']+=1
 print(len(c),dict(count))
if __name__=='__main__':
 for f in sys.argv[1:]:
  data=cells(f)
  print(f)
  for phase in sorted(set(k.split('/')[0] for k in data)):
   print(phase,end=' ');stats({k:v for k,v in data.items() if k.startswith(phase+'/')})
  for t in ('place','volume'):
   bad=[(k,v[:5]) for k,v in data.items() if v[0] and (not v[2] if t=='place' else abs(v[1]-v[3])>0.00001)]
   print(t,bad[:2])
 if len(sys.argv)==3:compare(*[cells(f) for f in sys.argv[1:]])
