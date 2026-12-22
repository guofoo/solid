from score import D,rows,table,csv,re,ast
out=[]
for tag,old in [('restored','ready'),('trial_final','trial')]:
 a=(D/(old+'.tsv')).read_bytes()
 assert a==(D/(tag+'.tsv')).read_bytes()
 case={r['key']:r for r in csv.DictReader((D/(tag+'.tsv')).open(),delimiter='\t')}
 lines=(D/(tag+'.log')).read_text().splitlines()
 step={l.split()[1]:l.split(' ',2)[-1] for l in lines if l.startswith('STEP ')}
 imports={l.split()[1]:l.split()[2:5] for l in lines if l.startswith('IMPORT ')}
 print(tag, len(case),len(step),len(imports))
 for k,r in case.items():
  assert r['ok']=='True'
  if k=='direct5':continue
  if r['exact']=='true':
   v,s,n=imports[k]
   dv,ds=float(v)-float(r['handV']),float(s)-float(r['handA'])
   assert abs(dv)<0.0005 and abs(ds)<0.0005 and n==r['faces']
   out.append([tag,k,n,v,s,dv,ds,step[k]])
  else:
   assert 'Omitted(Approximate' in step[k] and k not in imports
   out.append([tag,k,'-','-','-','-','-',step[k]])
 assert len(imports)==sum(r['exact']=='true' for r in case.values())
 assert all(l.endswith(' []') for l in lines if l.startswith('READBACK '))
print('max readback error',max(abs(r[5]) for r in out if r[2]!='-'),max(abs(r[6]) for r in out if r[2]!='-'))
table('step','tree key faces readV readA dV dA add',out)
diag=[]
for tag in ['noK','trace','swap']:
 for r in rows(tag,'BUILT'):
  diag.append([tag,*r[:4],*r[7:10],r[-1]])
table('diagnosis','tag key exact V A faces floors hollow reason',diag)
from math import pi
for tag in ['ready','trial']:
 fs=[l for l in rows(tag,'FACE') if l[0]=='app']
 for i,r,h in [(14,1,10),(24,3,8)]:
  f=fs[i];assert all(abs(float(z)-r)<1e-9 for z in f[7:9]) and abs(float(f[2])-2*pi*r*h)<1e-7
 assert abs(float(fs[15][2])-8*pi)<1e-7
 assert all(abs(float(fs[i][2])-8*pi/3)<1e-7 for i in [20,21,26,27])
print('bore and arc checks passed')
