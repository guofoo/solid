import os,re,math,csv,sys
from pathlib import Path
from collections import Counter
d,n,r=[Path(os.environ[k]) for k in ['D','N','R']]
eps=2**-52
def lines(file):
 return (d/(file+'.log')).read_text().splitlines()
def read(name):
 return {a[1]:a for s in lines(name) if s.startswith('REC\t') for a in [s.split('\t')]}
def table(name,header,data):
 with (d/(name+'6.tsv')).open('w') as f:
  out=csv.writer(f,delimiter='\t',lineterminator='\n');out.writerow(header.split());out.writerows(data)
def roundstep(e):
 return 10.**max(-3,math.ceil(math.log10(2*e))) if e>0 else .001
def oldtext(v,s):
 if s>.001:v=math.copysign(math.floor(abs(v)/s+.5)*s,v)
 return f'{v:.3f}'
def red():
 a=[]
 for l in lines('base6'):
  mt=re.match(r'(.+ shift .+): wrote (.+) for (.+), step (.+), expected (.+), raw (.+) ± (.+) \(allowance (.+)\)',l)
  if not mt:continue
  i,w,h,s,t,v,e,o=mt.groups()
  a.append([i,h,v,o,e,t,s,oldtext(float(v),float(t)),w])
 table('red','case truth raw oldAllowance unionAllowance oldStep unionStep oldText unionText',a)
 print('base red',len(a),sum(x[5]!=x[6] for x in a),sum(float(x[7])!=float(x[8]) for x in a),Counter(x[0].split()[0] for x in a))
def truth(b):
 p=[(-40,-25),(33,-31),(47,12),(5,38),(-29,21)]
 pi=math.pi
 return dict(box=5760000,turnedbox=5760000,bigbox=24e9,hexprism=1.5*math.sqrt(3)*37**2*60,oblique=sum(x*b-y*a for (x,y),(a,b) in zip(p,p[1:]+p[:1]))*35,cylinder=pi*900*90,cone=pi*30*(900+360+144),sphere=4*pi*40**3/3,torus=2*pi*pi*50*15**2)[b]
def share(m,e):return m/e if e else (math.inf if m else 0)
u=read('measured6')
def breakdown(a):
 err,area,reach,move=map(float,[a[5],a[6],a[7],a[10]])
 rem=err-(4*eps*reach+move)*abs(area)
 if abs(rem)<err*1e-14:rem=0.
 return (err,rem+move*abs(area),rem+4*eps*reach*abs(area),rem)
def margin():
 data=[]
 for k,a in u.items():
  if not k.startswith('MARGIN ') or a[2]!='true':continue
  _,b,how,dist=k.split()
  home,v=map(float,a[3:5]);ref=truth(b);ms=[abs(v-home),abs(v-ref)]
  err=breakdown(a)
  data.append([b,how,dist,v,home,ref,*ms,*err,*[share(m,e) for m in ms for e in err[:3]]])
 table('margin','body move mm volume home truth drift miss union noReach noMove retained driftShare driftNoReach driftNoMove share noReachShare noMoveShare',data)
 print('margin',len(data),Counter(x[1] for x in data))
 for j in range(12,18):
  t=max(data,key=lambda x:x[j]);print(j,'out',sum(x[j]>1 for x in data),'worst',*t[:3],t[6+(j>=15)],t[8+(j-12)%3],t[j])
 bad=[x for x in data if x[17]>1]
 print('noMove misses',Counter((x[0],x[1]) for x in bad))
 print('margin totals',Counter(a[2] for k,a in u.items() if k.startswith('MARGIN ')),len([s for s in lines('measured6') if s.startswith('ERR\tMARGIN')]))
 for k,a in u.items():
  if k.startswith(('PIN','SWEEP DE-L','SWEEP cube4000 x100mm','SWEEP cube2000 x100m')) and 'en=new' in k:print(k,*a[3:13])
red()
margin()
def load_dh(path):
 return {x['id']:x for x in csv.DictReader(open(path),delimiter='\t')}
def dhscore():
 ns={}
 exec((n/'dh/score_probe2.py').read_text().split('D = "/private/')[0],ns)
 text=lines('measured6')
 hdr=next(i for i,l in enumerate(text) if l.startswith('id\tgroup'))
 path=d/'dh6.tsv'
 path.write_text('\n'.join(text[hdr:])+'\n')
 dh=load_dh(path)
 rows=[]
 for k,x in dh.items():
  if x['exact']!='true':continue
  ref,c,method=ns['exact_ref'](x['ref_spec'],x['ref_vol_f64'],[x[f'ref_c{ax}_f64'] for ax in 'xyz'])
  a=u['DH '+k]
  miss=float(abs(ns['Decimal'](x['raw_vol'])-ref))
  err=breakdown(a)
  cc=[x['c'+ax+'_text'] for ax in 'xyz']
  wrong=sum(v!='UNAVAILABLE' and abs(ns['Decimal'](v)-c[j])>ns['last_unit'](v) for j,v in enumerate(cc))
  w=abs(ns['Decimal'](x['vol_text'])-ref)>ns['Decimal'](x['vol_step'])
  rows.append([k,ref,x['raw_vol'],miss,*err,*[share(miss,e) for e in err[:3]],int(w),wrong])
 table('dhShares','id hand raw miss union noReach noMove retained share noReachShare noMoveShare writtenOut centreOut',rows)
 print('DH',len(dh),len(rows), 'writtenV/C',sum(x[-2] for x in rows),sum(x[-1] for x in rows))
 for j in (8,9,10):
  x=max(rows,key=lambda a:a[j]);print(j,'outside',sum(a[j]>1 for a in rows),x[0],x[j])
 return dh
def costs():
 s4=read('s4cost6');r5=read('r5cost6')
 dh=load_dh(n/'dh/probe2_trial.tsv')
 data=[];inc=[]
 for name in ['SWEEP','NEAR','DH','PIN']:
  keys=[k for k in u if k.startswith(name+' ')]
  print(name,len(keys),'exact',sum(u[k][2]=='true' for k in keys),'missing r5',len(set(keys)-r5.keys()))
  for k in keys:
   a=u[k];b=r5[k];c=s4.get(k)
   if name=='DH':
    x=dh[k[3:]]
    c=a.copy()
    for idx,f in [(2,'exact'),(4,'raw_vol'),(5,'vol_err'),(11,'vol_step'),(12,'vol_text')]:c[idx]=x[f]
    c[13]=roundstep(float(x['area_err']))
    c[14]=roundstep(min(float(x['cd'+j]) for j in 'xyz'))
   assert c is not None and a[2]==b[2]==c[2],(k,a,b,c)
   near=float(a[7])<=float(a[8]) and float(a[9])<=1000.00000001
   z=[name,k,a[2],int(near),a[7],a[9],c[5],b[5],a[5],c[12],b[12],a[12]]
   marks=[]
   for j,f in [(11,'V'),(13,'A'),(14,'C')]:
    x,y,t=[float(h[j]) for h in [c,b,a]]
    z.extend([x,y,t])
    for label,old in [('S4',x),('R5',y)]:
     if t>old:
      marks.append(f+'>'+label)
      cause=('final reach replacing old face sum' if label=='R5' else 'round 5 move accounting')
      if f=='C':cause+=' through centre error'
      inc.append([name,k,a[2],int(near),f,label,old,t,cause])
   data.append(z+[','.join(marks)])
  print('coarser',Counter((y[4],y[5]) for y in inc if y[0]==name),'near',[(y[1],y[4],y[5]) for y in inc if y[0]==name and y[3]])
  print('changed readings',Counter((side) for z in data if z[0]==name for side,ind in [('S4',9),('R5',10)] if float(z[ind])!=float(z[11])))
 print('refusals',[(kind,len([s for s in lines(kind) if s.startswith(('ERR\tNEAR','ERR\tSWEEP'))])) for kind in ['measured6','r5cost6','s4cost6']])
 table('cost','set row exact near1m reach width S4err R5err unionErr S4written R5written unionWritten S4V R5V unionV S4A R5A unionA S4C R5C unionC coarser',data)
 table('coarser','set row exact near1m figure against oldStep newStep cause',inc)
 print('distinct rows',len(set(y[1] for y in inc)))
if any(x.startswith('id\tgroup') for x in lines('measured6')):dhscore()
if (d/'s4cost6.log').exists() and (d/'r5cost6.log').exists():costs()
