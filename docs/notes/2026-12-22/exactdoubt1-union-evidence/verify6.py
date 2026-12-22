from pathlib import Path
import os,collections,csv,re,math
d,r=map(lambda k:Path(os.environ[k]),('D','R'))
s=(r/'logs/branch-run2.txt').read_text()
a=re.findall(r'MARGIN (\w+) (\w+) r (\S+) exact true',s)
old={(i,j,int(float(k))) for i,j,k in a}
new={(x['body'],x['move'],int(x['mm'])) for x in csv.DictReader(open(d/'margin6.tsv'),delimiter='\t')}
print('exact lines, records, ID differences',sum('MARGIN' in t and 'exact true' in t for t in s.splitlines()),len(a),len(old^new))
print('per family',collections.Counter(i for i,j,k in new))
for tab in ['margin6','dhShares6']:
 data=list(csv.DictReader(open(d/(tab+'.tsv')),delimiter='\t'))
 print(tab)
 for col in ['share','noReachShare','noMoveShare']:
  sub=[x for x in data if float(x[col])>1]
  print(col,len(sub), collections.Counter(x['move'] for x in sub) if tab=='margin6' else [x['id'] for x in sub][:4])
 print('both terms needed',sum(float(x['noReachShare'])>1 and float(x['noMoveShare'])>1 for x in data))
 if tab=='dhShares6':
  print('DH moved rows out without reach',sum(float(x['noReachShare'])>1 and float(x['noReach'])>float(x['retained']) for x in data))
  print('DH without move',[(x['id'],x['miss'],x['union'],x['noMove']) for x in data if float(x['noMoveShare'])>1])
for t in ['r5cost6','s4cost6','measured6']:
 print(t)
 for x in (d/(t+'.log')).read_text().splitlines():
  if re.match(r'REC\t(SWEEP (cube4000 x100mm|cube2000 x100m|DE-L shelled-where-placed)|PIN copies) en=new',x):print(x.split('\t')[1],*[x.split('\t')[i] for i in (5,11,12)])
def records(t):
 return {x[1]:x for l in (d/(t+'.log')).read_text().splitlines() if l.startswith('REC\t') for x in [l.split('\t')]}
v=records('r5cost6')
oldcost={k:(float(m),float(n),float(p)) for k,m,n,p in re.findall(r'((?:NEAR|SWEEP) [^\n]*?en=\w+) exact \w+ Ve \S+ Vs (\S+) Vw \S+ As (\S+) Aw \S+ Cs (\S+)',s)}
print('saved cost',len(oldcost),'mismatch',sum(k not in v or tuple(float(v[k][i]) for i in [11,13,14])!=x for k,x in oldcost.items()))
for f in ['s4cost6','r5cost6']:
 base=records(f)
 union=records('measured6')
 print(f,'raw volume changes',sum(float(v[4])!=float(union[k][4]) for k,v in base.items() if k in union))
