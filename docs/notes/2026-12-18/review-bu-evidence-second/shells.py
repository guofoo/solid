from table import *
from hand import parse
import json
p=Path(os.environ['SECOND'])
db=read(p/'new-thin.out');data={}
for l in open(p/'exhibits.out'):
 if not l.startswith(('h:','b:')):continue
 name,s=l.split(' ',1);data[name]=json.loads(s)
def step(e):return 10**max(-3,math.ceil(math.log10(float(e)*2)))
out=open(p/'walls.tsv','w')
for tag,h in data.items():
 if not tag.startswith('h:a:W-'):continue
 key=tag[4:];_,k,n,i=key.split('-');k=float(k);n=int(n);t=float(i)*1e-8
 V=(64*t-4*t*t if n==2 else 52*t-2*t*t)*24*k**3
 A=(3072-64*t-8*t*t if n==2 else 2496+56*t-4*t*t)*k**2
 Z=0.;Y=12*k;X=0. if n==2 else -t/2*(20-t)*(12-2*t)*k/(52*t-2*t*t)
 r=db[(key,'2','false')];q=[step(r[3]),step(r[5]),*[step(r[7])]*3]
 v=parse(h);s=v[3:4]+v[5:]+['unavailable']*4
 misses=[round(abs(float(s[j])-x)/q[j],4) if s[j]!='unavailable' else '-' for j,x in enumerate([V,A,X,Y,Z])]
 main=data.get('b:a:'+key,{});mesh=data.get('h:m:'+key,{})
 print(key,round(V,10),round(A,9),s[0],s[1],*misses,'branch' if not main.get('mass_note') else 'shared',parse(mesh)==v,sep='\t',file=out)
out.close()
