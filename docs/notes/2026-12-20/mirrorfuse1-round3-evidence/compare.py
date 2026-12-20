import ast,csv,collections,math,sys
from pathlib import Path
s=Path(__file__).resolve().parent
def load(which):
 rows={}
 for l in open(s/(which+'.log')):
  l=l.replace('\tNO_MESH\t','\tvol=none\tdv=none\tat=NONE\texact=none\t')
  if '\tvol=' not in l:continue
  p=l.rstrip('\n').split('\t')
  k=tuple(p[:-5]);rows[k]=[v.split('=',1)[1] for v in p[-5:]]
 return rows
def grade(data,p):
 v,d,a,e,w=data
 if w:return 'failed'
 assert e=='true'
 return 'right' if a!='NONE' and math.dist(ast.literal_eval(a),p)<.0001 else 'silent'
name=sys.argv[1]
sides=sys.argv[2:]
values=[load(i+'-'+name) for i in sides]
assert all(x.keys()==values[0].keys() for x in values)
first=name=='both'
keys=['repeat','pick','reader','hand','fixed','slot0'] if first else ['repeat','pick','reader','state','hand']
counts=collections.Counter()
with open(s/(name+'-'+sides[-1]+'.tsv'),'w') as f:
 t=csv.writer(f,delimiter='\t',lineterminator='\n')
 t.writerow(keys+[i+'_'+h for i in sides for h in ['volume','delta','centroid','exact','sentence','grade']])
 for k in sorted(values[0]):
  p=ast.literal_eval(k[keys.index('hand')])
  if first and k[1]=='copy' and k[2]=='offset':
   if k[0]=='circle':p[0]+=math.cos(math.radians(80))-1;p[1]+=math.sin(math.radians(80))
   if k[0]=='mirror':p[0]-=2
  row=list(k);row[keys.index('hand')]=p
  for side,v in zip(sides,values):
   g=grade(v[k],p)
   row+=v[k]+[g]
   counts[side,k[1],g]+=1
   counts[side,'all',g]+=1
   if v[k]!=values[0][k]:counts[side,k[1],'diff']+=1
  t.writerow(row)
print(len(values[0]))
for key in sorted(set((a,b) for a,b,_ in counts)):print(*key,*[counts[key+(c,)] for c in ['right','failed','silent','diff']])
