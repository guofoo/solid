from pathlib import Path
from decimal import *
import math,json
r=Path(__file__).resolve().parents[1];o=r.parent
getcontext().prec=75;D=Decimal;pi=D('3.141592653589793238462643383279502884197169399375105820974944592307816406286')
def ref(radius,n):
 t=D(1);s=t;q=(radius/10)**2
 for i in range(100):
  t*=q*(i-D('.5'))/(i+1)*(i+D('.5'))/(i+2);s+=t
 return n*(4000*pi-2*pi*10*radius**2*s)
def shown(v,rho):return f'{(v/1000)*rho:.3f}'
def run(name,n):
 d=r/'side';a=json.loads((d/(name+'.solid')).read_text());h=m=0
 for k in ['head','main']:
  value=next(float(f[3]) for s in (r/(k+'-side.tsv')).read_text().splitlines() if (f:=s.split('\t'))[1:3]==['S/'+name,'v'])
  if k=='head':h=value
  else:m=value
 t=ref(D('2.7'),n);tb=ref(D.from_float(2.7),n);print(name,t,tb,D.from_float(h),m)
 best=None
 for j in range(11000,48000):
  cut=(D(j)+D('.5'))/1000
  rho0=float(cut*1000/((t+D.from_float(h))/2))
  for rho in [rho0,math.nextafter(rho0,0),math.nextafter(rho0,math.inf)]:
   real=t*D.from_float(rho)/1000; real2=tb*D.from_float(rho)/1000
   a1=shown(h,rho);a2=shown(m,rho);target=f'{real:.3f}'
   safe=min(abs(real-cut),abs(real2-cut),abs(D.from_float((h/1000)*rho)-cut))
   if a1!=a2 and a2==target and f'{real2:.3f}'==target and float(safe)>0 and (best is None or safe>best[0]):best=(safe,rho,real,real2,a1,a2); 
 if best:
  print('chosen',best);key='cusp-'+name;a['items'][-1]['density']=best[1]
  (r/'cusp').mkdir(exist_ok=True);(r/'cusp'/(key+'.solid')).write_text(json.dumps(a,indent=2))
  return [key,float(t),str(best[2]),best[1]]
rows=[run('mirror-cross-2.7',2),run('pattern-cross-2.7',4)];(r/'cusp.json').write_text(json.dumps([v for v in rows if v],indent=2))
