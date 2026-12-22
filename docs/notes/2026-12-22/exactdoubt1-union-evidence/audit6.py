import csv,re,os,math,collections
from pathlib import Path
d,n,r=map(lambda k:Path(os.environ[k]),('D','N','R'))
def load(name):return list(csv.DictReader(open(d/(name+'6.tsv')),delimiter='\t'))
def read(t):return {x[1]:x for l in (d/(t+'6.log')).read_text().splitlines() if l.startswith('REC\t') for x in [l.split('\t')]}
def table(t,h,b):
 with open(d/(t+'6.tsv'),'w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(h.split());w.writerows(b)
a=read('measured')
def dh(t):
 q=(d/(t+'6.log')).read_text().splitlines()
 i=next(i for i,v in enumerate(q) if v.startswith('id\tgroup'))
 return {x['id']:x for x in csv.DictReader(q[i:],delimiter='\t')}
b=dh('r5cost');c={x['id']:x for x in csv.DictReader(open(n/'dh/probe2_trial.tsv'),delimiter='\t')};e=dh('measured')
print('DH raw diff',sum(float(x['raw_vol'])!=float(c[k]['raw_vol']) for k,x in e.items()))
w=[]
for k,x in e.items():
 for i in ['vol_text','area_text','cx_text','cy_text','cz_text']:
  y,z,a1=c[k][i],b[k][i],x[i]
  if a1!=z or a1!=y:w.append([k,i,y,z,a1])
table('dhWritten','row field S4 R5 union',w)
print('dh text changes',collections.Counter((i,x!=z,y!=z) for k,i,x,y,z in w))
for key in ('vol_text','area_text','cx_text','cy_text','cz_text'):
 print(key, sum(1 for k,i,x,y,z in w if i==key and y!=z and z=='0'))
data=load('cost')
print('near rows',collections.Counter((x['set'],x['exact']) for x in data if x['near1m']=='1'))
for f in ['S4','R5']:
 for grp in ['DH','SWEEP','NEAR']:
  m=[x for x in data if x['set']==grp]
  print(f,grp,[(j,sum(float(x[f+j])<float(x['union'+j]) for x in m),sum(float(x[f+j])>float(x['union'+j]) for x in m)) for j in 'VAC'])
for v in ['factor','standing']:
 fails=re.findall(r': wrote (\S+) for ([^,]+), step ([^,]+), expected ([^,]+), raw (\S+) ± (\S+) \(allowance', (d/(v+'6.log')).read_text())
 print(v,len(fails),'raw',sum(abs(float(x)-float(h))>float(p) for _,h,_,_,x,p in fails),'step',sum(i!=j for _,_,i,j,_,_ in fails),'written',sum(abs(float(l)-float(h))>float(i) for l,h,i,j,_,_ in fails))
s=(r/'logs/branch-run2.txt').read_text()
rc={k:(float(m),float(q),float(p)) for k,m,q,p in re.findall(r'((?:NEAR|SWEEP) [^\n]*?en=\w+) exact \w+ Ve \S+ Vs (\S+) Vw \S+ As (\S+) Aw \S+ Cs (\S+)',s)}
print('r5 saved',collections.Counter(k.split()[0] for k in rc))
for k in ('NEAR Shell005 circular at 100000 en=new','NEAR Shell1 circular at 100000 en=new'):
 x=a[k];print(k,'area',x[6],'reach',x[7],'move',float(x[10])*float(x[6]),'final',float(x[7])*4*2**-52*float(x[6]))
m=load('margin')
for name,ops in [('placed',('x','xyz','odd')),('mirrored',('mirror','mirrorz')),('turned',('turn','turnfar')),('back',('outback','mirrorback'))]:
 sub=[x for x in m if x['move'] in ops]
 print(name,len(sub),*[max(float(x[k]) for x in sub) for k in ('share','noReachShare','noMoveShare')])
print('DH all costs',collections.Counter((x['figure'],x['oldStep'],x['newStep']) for x in load('coarser') if x['set']=='DH'))
print('S4 + R5 overlap',sum(x['coarser'].count('V>')==2 for x in data))
