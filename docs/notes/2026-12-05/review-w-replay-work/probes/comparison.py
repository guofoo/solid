from pathlib import Path
from collections import Counter,defaultdict
from math import *
import json,re,csv,sys
from decimal import Decimal
r=Path(__file__).resolve().parents[1];old=r.parent
t=json.loads((old/'truth.json').read_text());side=json.loads((r/'side-ref-all.json').read_text())
gates={'knob2.solid':22036.26582243739,'knob-hole-timeout.solid':21954.234888208593,'tools/gate/parts/pb2.solid':248503.23891154383,'samples/flange.solid':77851.39346223604,'pillow-v1.solid':191555.39785027574,'pillow.solid':215555.39785027574,'cap.solid':85877.94233713}
if (r/'oracle-rows.json').exists():overrides=json.loads((r/'oracle-rows.json').read_text())
else:overrides={}
if (r/'gate-oracles.json').exists():
 for name,ref in json.loads((r/'gate-oracles.json').read_text()).items():overrides.setdefault(name,{}).update(ref)
for extra in ['author-independent','sheave-independent','loft-flange','followup-independent','surface-independent','remaining-independent']:
 if not (r/(extra+'.json')).exists():continue
 for name,ref in json.loads((r/(extra+'.json')).read_text()).items():overrides.setdefault(name,{}).update(ref)
if (r/'clamp-oracles.json').exists():
 for name,ref in json.loads((r/'clamp-oracles.json').read_text()).items():overrides.setdefault(name,{}).update(ref)
if (r/'gate-step.json').exists():
 for name,ref in json.loads((r/'gate-step.json').read_text()).items():
  for k,v in ref.items():
   if name.startswith('W/') and (name[2:],k) in {(f[0],f[1]) for s in (old/'area-centre.tsv').read_text().splitlines() if len(f:=s.split('\t'))>=6}:continue
   if name.startswith('W/') and k=='area' and t.get(name[2:],{}).get('area') is not None:continue
   overrides.setdefault(name,{}).setdefault(k,v)
ac={(f[0],f[1]):float(f[5]) for s in (old/'area-centre.tsv').read_text().splitlines() if len(f:=s.split('\t'))>=6}
allsets=['corpus','author','gate','side','tubes','mixed','cusp']
E={}
def read(n):
 q={};errs={}
 for group in allsets:
  p=r/(n+'-'+group+'.tsv')
  if not p.exists():continue
  hindex=-1
  for s in p.read_text().splitlines():
   f=s.split('\t')
   if len(f)>1 and f[1]=='G/samples/handle-and-funnel.solid':
    if f[0]=='ERR' or f[2]=='v':hindex+=1
    f[1]+='#'+['8','6','3'][hindex]
   if len(f)==9 and f[0]=='Q':q[f[1],f[2]]=dict(value=float(f[3]),error=float(f[4]),text=f[5],step=float(f[6]),exact=f[7]=='true',truth=float(f[8]))
   elif f[0]=='ERR':errs[f[1]]=f[-1]
 return q,errs
H,he=read('head');M,me=read('main')
first=[]
for n in {i[0] for i in H} & {i[0] for i in M}:
 a=H.get((n,'v'));b=M.get((n,'v'))
 if a and b and a['exact']!=b['exact']:first.append([n,a['text'],a['exact'],b['text'],b['exact']])
with (r/'first-worker-representation.tsv').open('w') as fp:
 w=csv.writer(fp,delimiter='\t',lineterminator='\n');w.writerow(['document','first branch volume','branch exact','first main volume','main exact']);w.writerows(sorted(first))
for hp in sorted(r.glob('head-retry-*.tsv')):
 mp=r/hp.name.replace('head-','main-',1)
 if not mp.exists():continue
 def finished(p):
  lines=[s.split('\t') for s in p.read_text().splitlines() if s.startswith('Q\t')]
  return lines if len(lines)>6 and all(len(f)==9 and f[7]=='true' for f in lines) else []
 ha,ma=finished(hp),finished(mp)
 if not ha or not ma:continue
 for dst,ls in [(H,ha),(M,ma)]:
  name=ls[0][1]
  for i in list(dst):
   if i[0]==name:del dst[i]
  for f in ls:dst[f[1],f[2]]=dict(value=float(f[3]),error=float(f[4]),text=f[5],step=float(f[6]),exact=True,truth=float(f[8]))

tube=json.loads((r/'tubes.json').read_text());tube['mixed-centre']=json.loads((r/'mixed.json').read_text())
def oracle(n,k,row):
 fam,name=n.split('/',1);suffix=name.split('#')[0]
 if fam=='C':
  if k.startswith('mass'):
   return next(Decimal(line.split()[5]) for line in (r/'mass-second.log').read_text().splitlines() if line.startswith(name+' 64 '))
  if k=='v':
   return float(next(line.split()[3] for line in (r/'mass-second.log').read_text().splitlines() if line.startswith(name+' 64 ')))
  return oracle('S/'+name[5:],k,row)
 if k.startswith('mass'):
  v=oracle(n,'v',H.get((n,'v'),M.get((n,'v'))))
  if v is None:return None
  if fam=='E':rho=1
  elif fam=='T':rho=1
  else:
   if fam=='W':p=old/'parts'/(suffix+'.solid')
   elif fam=='S':p=r/'side'/(suffix+'.solid')
   else:p=Path(suffix)
   a=json.loads(p.read_text())['items'];ident=None
   if '#' in name:ident=int(name.rsplit('#',1)[1])
   if fam=='G' and ident is None:ident=gateid[name]
   item=next(i for i in a if i['id']==ident) if ident is not None else a[-1];rho=item.get('density',1)
  return v*rho/(1000000 if k=='mass-kg' else 1000)
 if k in overrides.get(n,{}):return overrides[n][k]
 if fam=='S':
  x=side[suffix]
  if '#' in name:
   i=int(name.rsplit('#',1)[1]);return ({'v':1452,'area':2*(132+132+121),'x':0.,'y':0.,'z':0.,'face0':11*12} if i==1 else {'v':pi*3.4**2*10,'area':2*pi*3.4*(3.4+10),'x':25.,'y':0.,'z':0.}).get(k)
  return x.get(k)
 if fam=='T':return tube[name].get(k)
 if fam=='G':
  if k=='v':return gates.get(name,gates.get(Path(name).name))
  return None
 if fam=='W':
  a=t[suffix];v=a['vol']
  if k=='v':return v[int(name.split('#')[1])-1] if isinstance(v,list) else v
  if (suffix,k) in ac:return ac[suffix,k]
  if k=='area':return a.get('area')
  return None
 if k=='v' and isfinite(row['truth']):return row['truth']
 return None
gateid={s.split(' | ')[0]:int(s.split(' | ')[1].rsplit('#',1)[-1]) for s in Path('tools/gate/volumes.txt').read_text().splitlines() if s and not s.startswith('#')}
def dec(s):return len(s.split('.')[1]) if '.' in s else 0
def correct(v,q):
 if v is None:return None
 if isinstance(v,Decimal):return abs(Decimal(q['text'])-v)<=Decimal(str(q['step']))/2
 return abs(float(q['text'])-v)<=q['step']/2+max(1e-14,abs(v)*2e-16)
def contains(v,q):return None if v is None else abs(q['value']-float(v))<=q['error']
def stars(v):return '?' if v is None else 'yes' if v else 'no'
def disp(k,q):
 s=q['text'];approx='' if q['exact'] else 'about '
 if k=='v':return ('volume ' if q['exact'] else 'about ')+s+' mm3'
 if k=='area':return ('area ' if q['exact'] else 'about ')+s+' mm2'
 if k.startswith('face'):return approx+s+' mm2'
 if k.startswith('mass-'):return 'Mass '+approx+s+' '+k.split('-')[1]
 return s
def compare():
 full=[];cnt=Counter();docs=defaultdict(set);tot=defaultdict(set)
 for n,k in sorted(set(H)|set(M)):
  a=H.get((n,k));b=M.get((n,k));fam=n.split('/')[0];primary=k in ['v','area','x','y','z','face0'] or k.startswith('mass')
  if not a or not b:continue
  ref=oracle(n,k,a);sa=disp(k,a);sb=disp(k,b);ca=correct(ref,a);cb=correct(ref,b);ia=contains(ref,a);ib=contains(ref,b)
  if sa==sb:cl='same'
  elif a['exact']!=b['exact']:cl='representation'
  elif a['step']>b['step']:cl='coarser'
  elif a['step']<b['step']:cl='finer-'+('unverified' if ref is None else 'inside' if ia else 'miss')
  else:cl='same-step-different'
  chars='same' if sa==sb else 'fewer' if dec(a['text'])<dec(b['text']) else 'more' if dec(a['text'])>dec(b['text']) else 'different'
  proven='branch-wrong/main-right' if ca is False and cb is True else 'branch-right/main-wrong' if ca is True and cb is False else 'both-wrong' if ca is False and cb is False else 'both-right' if ca is True and cb is True else 'no-reference'
  full.append([fam,n,k,sa,sb,ref if ref is not None else '',a['value'],a['error'],a['step'],b['value'],b['error'],b['step'],stars(ia),stars(ib),stars(ca),stars(cb),cl,chars,proven])
  if primary:
   for key in [('step',cl),('characters',chars),('accuracy',proven)]:
    cnt[(fam,)+key]+=1;docs[(fam,)+key].add(n)
   tot[fam].add(n)
 header=['group','document','quantity','branch','frozen/main','reference','branch value','branch half-width','branch step','main value','main half-width','main step','branch bound holds','main bound holds','branch digit right','main digit right','step class','printed-decimal class','reference verdict']
 for fname,rows in [('comparison-all.tsv',full),('comparison-changed.tsv',[row for row in full if row[3]!=row[4]]),('comparison-primary.tsv',[row for row in full if row[2] in ['v','area','x','y','z','face0'] or row[2].startswith('mass')])]:
  with (r/fname).open('w') as fp:
   w=csv.writer(fp,delimiter='\t',lineterminator='\n');w.writerow(header);w.writerows(rows)
 with (r/'comparison-counts.tsv').open('w') as fp:
  print('group','basis','class','quantities','distinct roots',sep='\t',file=fp)
  for key,num in sorted(cnt.items()):print(*key,num,len(docs[key]),sep='\t',file=fp)
 with (r/'comparison-errors.tsv').open('w') as f:
  for n in sorted(set(he)|set(me)):print(n,he.get(n,''),me.get(n,''),sep='\t',file=f)
 print('roots paired', {k:len(v) for k,v in tot.items()},'Q',len(full))
if __name__=='__main__':compare()
