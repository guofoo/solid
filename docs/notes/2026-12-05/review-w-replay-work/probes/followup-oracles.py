from pathlib import Path
from math import *
import re,json,csv,collections
r=Path(__file__).resolve().parents[1];old=r.parent
src=(old/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index('if __name__')]);N=nodes(48)
quad=lambda f,a,b:G(f,a,b,N)
base=json.loads((r/'oracle-rows.json').read_text());tr=json.loads((old/'truth.json').read_text());ae=json.loads((r/'author-independent.json').read_text())
rows={};faces={}
def reg(n,ar=None,c=None,ff=None,**kw):
 s=rows.setdefault(n,{})
 if ar is not None:s['area']=ar
 if c is not None:s.update(zip('xyz',c))
 if ff:faces[n]=ff
 s.update(kw)
def both(name,ar=None,c=None,ff=None,**k):
 for far in ['',', a million out']:reg('E/'+name+far,ar,[c[0]+(1e6 if far else 0),*c[1:]] if c is not None else None,ff,**k)
def rnd(a,b,c,rr):
 x,y,z=a-2*rr,b-2*rr,c-2*rr
 f=[x*y,x*z,y*z,x*pi*rr/2,y*pi*rr/2,z*pi*rr/2,pi*rr*rr/2]
 return 2*sum(f[:3])+4*sum(f[3:6])+8*f[6],f
for p in (old/'parts').glob('*.solid'):
 n=p.stem;k='W/'+n;it=json.loads(p.read_text())['items'];v=tr[n]['vol'];one=it[0];sh=one.get('shape',{});ax=one.get('position',[0,0,0])
 if n.startswith('chart-'):
  m=re.fullmatch(r'chart-([\d.]+)(?:-(?:at|world)-([\d.]+))?',n);z=float(m[1]);x=float(m[2] or 0)
  reg(k,2*(200+30*z),[x+10,5,z/2],[200,10*z,20*z])
 elif n.startswith('decision-'):
  x,y,z=[sh[s] for s in ['width','height','depth']];ff=[x*y,x*z,y*z];a=2*sum(ff);c=[0]*3
  if len(it)>1:
   dims=[x,y,z];B=it[1];q=[B['shape'][s] for s in ['width','height','depth']]
   near=[B['position'][i]-q[i]/2 for i in range(3)];loss=[dims[i]/2-near[i] for i in range(3)]
   removed=prod(loss);c=[-removed*(near[i]+loss[i]/2)/v for i in range(3)]
   for i,j in [(0,1),(0,2),(1,2)]:ff.extend([loss[i]*loss[j],dims[i]*dims[j]-loss[i]*loss[j]])
  reg(k,a,c,ff)
 elif n.startswith(('million-radius','placed-','translate-case')) and sh.get('type')=='box' and len(it)>1:
  x,y,z=[sh[s] for s in ['width','height','depth']];rad=it[1]['shape']['radius'];dx=it[1]['position'][0]-ax[0];q=pi*rad**2*y
  ff=[x*z-pi*rad**2,x*y,y*z,2*pi*rad*y];reg(k,2*sum(ff[:3])+ff[3],[ax[0]-dx*q/v,ax[1],ax[2]],ff)
 elif n.startswith('shallow-') or n=='replay-cone':
  a,b,h=[sh[j] for j in ['radius','top_radius','height']];ff=[pi*a*a,pi*b*b,pi*(a+b)*hypot(a-b,h)]
  c=h*(b-a)*(a+b)/(4*(a*a+a*b+b*b));reg(k,sum(ff),[0,c,0],ff)
 elif n in ['replay-box','tiny']:
  x,y,z=[sh[i] for i in ['width','height','depth']];ff=[x*y,x*z,y*z];reg(k,2*sum(ff),ax,ff)
 elif n in ['ball-bore','sphere-revolved-bore']:
  h=sqrt(144-16);ff=[48*pi*h,16*pi*h];reg(k,sum(ff),[0]*3,ff+[a/2 for a in ff])
 elif n=='replay-ball' or n=='import-export-ball':reg(k,400*pi,[0]*3,[400*pi])
 elif n in ['cone-bore','cone-apex-bore','frustum-bore']:
  A=9;B=1 if n=='frustum-bore' else 0;ri=2.5 if B else 2;h=18*(A-ri)/(A-B)
  ff=[pi*(A*A-ri*ri),2*pi*ri*h,pi*(A+ri)*hypot(h,A-ri)]
  z=quad(lambda u:(u-9)*pi*((A+(B-A)*u/18)**2-ri*ri),0,h)/v
  reg(k,sum(ff),[0,z,0],ff+[a/2 for a in ff])
 elif n=='conical-tool':
  ff=[pi*(100-36),pi*(100-4),400*pi,pi*8*hypot(4,20)]
  y=-quad(lambda t:t*pi*(4-.2*t)**2,-10,10)/v;reg(k,sum(ff),[0,y,0],ff)
 elif n in ['grazing','breakout','tangent','wall-near-inside','wall-near-outside']:
  x=it[1]['position'][0];rad=5;d=max(-rad,min(rad,20-x));w=sqrt(max(0,rad*rad-d*d));theta=acos(d/rad);clip=rad*rad*(pi-theta)+d*w
  ff=[1200-clip,800,600,600-40*w,40*rad*(pi-theta)];c=-(x*clip-2*w**3/3)*20/v;reg(k,2*ff[0]+2*ff[1]+ff[2]+ff[3]+ff[4],[c,0,0],ff)
 elif n in ['all-corner','shelled-fillet']:
  a,f=rnd(26,22,18,3)
  if n=='shelled-fillet':
   b,g=rnd(24,20,16,2);a+=b;f.extend(g)
  reg(k,a,[0]*3,f)
 elif n=='step-near':
  h=20-.00001;reg(k,1800+120*h,[0,-.000005,0],[900,30*h])
 elif n=='draft-pocket':
  R=it[1]['sketch']['curves'][0]['radius'];h=6;b=R-h*tan(radians(7))
  ff=[900-pi*R*R,900,600,pi*b*b,pi*(R+b)*hypot(h,R-b)]
  m=quad(lambda t:(10-t)*pi*(R-(R-b)*t/h)**2,0,h)
  reg(k,ff[0]+ff[1]+4*ff[2]+ff[3]+ff[4],[0,0,-m/v],ff)
 elif n.startswith(('coax-union','coax-intersection','coax-opposed-through')) or n=='concentric-tools':
  rad=5 if 'union' in n else 5.00001;ff=[900-pi*rad**2,6000,2*pi*rad*200];reg(k,2*ff[0]+4*ff[1]+ff[2],[0]*3,ff)
 elif n in ['opposed-1e-5','opposed-3e-5','concentric'] or n.startswith('same-pattern-') or n.startswith('boolean-'):
  if 'concentric'==n:continue
  d=abs(it[2].get('hole',{}).get('at',{}).get('point',[0])[0]) if n.startswith('opposed') else 1e-5 if '1e-5' in n else 3e-5
  rad=5;u=pi*25+50*asin(d/10)+d*sqrt(25-d*d/4);per=10*pi+20*asin(d/10)
  reg(k,2*(900-u)+24000+200*per,[-100*u*d/v,0,0],[900-u,6000,200*per/2,200*per/4])
 elif n.startswith('quarter-'):
  pts=it[0]['sketch']['points'];R=max(p['at'][0] for p in pts);h=max(p['at'][1] for p in pts);sector=pi*R**2/4;ff=[sector,R*h,pi*R*h/2]
  reg(k,2*sector+2*R*h+ff[-1],[4*R/(3*pi),h/2,-4*R/(3*pi)],ff)
 elif n.startswith('seat-'):
  x=it[-1]['hole']['at']['point'][0];d=15-x;w=sqrt(max(0,25-d*d));theta=acos(d/5);cap=25*(pi-theta)+d*w;mc=x*cap-2*w**3/3
  ff=[900-cap,900-4*pi,600,600-12*w,cap-4*pi,56*pi,60*(pi-theta)]
  reg(k,ff[0]+ff[1]+3*600+ff[3]+ff[4]+ff[5]+ff[6],[-(6*mc+14*4*pi*x)/v,-(6*cap*7-14*4*pi*3)/v,0],ff)
 elif n=='replay-fillet':
  ff=[800,1200,800-2*40,1200-2*40,600-4*(1-pi/4),40*pi];reg(k,sum(ff)+ff[4],ae['E/a box, one edge filleted 2'] and [ae['E/a box, one edge filleted 2'][i] for i in 'xyz'],ff)
 elif n.startswith(('round-rim-chamfer','round-rim-fillet')):
  h=18;R=10;b=8;t=2
  if 'fillet'in n:
   shoulder=2*pi*t*(b*pi/2+t);M=quad(lambda a:(8+t*sin(a))*pi*(b+t*cos(a))**2*t*cos(a),0,pi/2)
  else:shoulder=pi*(R+b)*hypot(t,2);M=quad(lambda u:(8+u)*pi*(10-u)**2,0,2)
  ff=[pi*100,pi*64,2*pi*10*18,shoulder];reg(k,sum(ff),[0,(M-pi*100*18)/v,0],ff)
 elif n in ['torus-arcs-bore','primitive-torus-bore','torus-bore']:
  a=12;b=3;f=[4*pi*b*(a*pi/2+b),4*pi*a*b];reg(k,sum(f),[0]*3,f+[v/2 for v in f])
 elif n=='torus-revolved-arcs':reg(k,4*pi*pi*12*3,[0]*3,[2*pi*3*(12*pi+6),2*pi*3*(12*pi-6),4*pi*pi*12*3])
 elif n.startswith('torus-plane-x'):
  kx=it[2]['position'][0]-25
  def f(u):
   rr=12+3*sin(u);return -36*cos(u)**2*rr*sqrt(max(0,rr*rr-kx*kx))
  lo=asin(max(-1,min(1,(abs(kx)-12)/3)));reg(k,c=[quad(f,lo,pi/2)/v,0,0] if v else None)
for name in ['mirror','pattern']:
 for stem,key in [('pole','ball-trim-pole'),('cross','replay-cross'),('fillet','round-rim-fillet')]:
  n=name+'-'+stem;it=json.loads((old/'parts'/(n+'.solid')).read_text())['items'];src=dict(base.get('W/'+key,{}));src.update(rows.get('W/'+key,{}))
  if not all(i in src for i in ['area','x','y','z']):continue
  c=[src[i] for i in 'xyz'];feat=it[-1][name]
  if name=='mirror':
   c[{'xy':2,'xz':1,'yz':0}[feat['plane']]]=feat['offset'];num=2
  else:num=feat['count'];c['xyz'.index(feat['axis'])]+=feat['spacing']*(num-1)/2
  reg('W/'+n,num*src['area'],c,faces.get('W/'+key) or [val for k,val in src.items() if k.startswith('face')])
for n in ['tube-0.00016','tube-0.00022','tube-0.0003','tube-0.0004','tube-0.003','tube-0.001','mixed-centre']:
 p=r/'tubes'/(n+'.solid')
 if not p.exists():continue
 it=json.loads(p.read_text())['items'];A,B=[it[j]['shape']['radius'] for j in [0,1]];h=it[0]['shape']['height'];reg('T/'+n,ff=[pi*(A*A-B*B),2*pi*A*h,2*pi*B*h])
for g,n,ff in [('W','two-roots#1',[10*12,12*11,10*11]),('W','two-roots#2',[pi*9,60*pi]),('S','two-new-roots#1',[11*12,11*11]),('S','two-new-roots#2',[pi*3.4**2,2*pi*3.4*10])]:reg(g+'/'+n,ff=ff)
for d in [5,7]:
 n=f'a hole {d} deep from each side of a plate';depth=min(12,2*d);v=14400-pi*9*depth;A=2*(1200+480+360)+6*pi*depth-(18*pi if d==7 else 0)
 both(n,A,[-4*9*pi*depth/v,-3*9*pi*depth/v,6],[1200-9*pi,480,360,6*pi*d,6*pi*depth,9*pi])
both('a Loft of two circles (10, 5, 20)',pi*(125+15*hypot(5,20)),[0,0,20*(100+100+75)/(4*175)],[100*pi,25*pi,15*pi*hypot(5,20)])
both('a Sweep of a D along 25',16*pi+(8+4*pi)*25,[5+16/(3*pi),6,12.5],[8*pi,200,100*pi])
both('a cylinder shelled 2, its top open',2*pi*10*30+2*pi*8*26-2*pi*64,[0,-64*18/(2000-64*18),0],[100*pi,64*pi,36*pi,400*pi,288*pi])
for n,rr in [('a ball',10),('a ball r0.7',.7),('a ball r500',500),('a ball moved and turned',10),('two balls mirrored',10)]:
 both("(facets' table) "+n,ff=[4*pi*rr*rr])
for n in ['a box','a cylinder','a ball r 10','a cone (frustum 6/2, 15)']:
 f={'a box':[200,300,600],'a cylinder':[100*pi,800*pi],'a ball r 10':[400*pi],'a cone (frustum 6/2, 15)':[36*pi,4*pi,8*pi*hypot(4,15)]}[n];both(n,ff=f)
for name,R,rr in [('a torus',20,5),('a torus 10/9',10,9),('a torus 50/1',50,1)]:both("(facets' table) "+name,ff=[4*pi*pi*R*rr])
for name,R,b,h in [('a frustum',10,4,20),('a cone',10,0,20),('a cone r1 h50',1,0,50),("a needle (a cone's tip)",.3,0,30),('a cylinder',10,10,20),('a long thin rod',.5,.5,200)]:
 both("(facets' table) "+name,ff=[pi*R**2,pi*b**2,pi*(R+b)*hypot(h,R-b)])
for name in ae:
 if 'box with' in name and 'fillet' in name or 'a block with one tiny fillet' in name:
  rr=5 if 'filleted 5' in name else .2 if 'tiny' in name else 2
  if 'every edge' in name:faces[name]=rnd(40,20,30,rr)[1]
  else:
   count=4 if 'four edges' in name else 1
   faces[name]=[600-count*rr*rr*(1-pi/4),rr*pi*20]+[40*(side-t*rr) for side in [20,30] for t in [0,1,2]]
for f in [r/'head-corpus.tsv',r/'head-author.tsv',r/'head-side.tsv',r/'head-tubes.tsv',r/'head-mixed.tsv',r/'main-corpus.tsv',r/'main-author.tsv',r/'main-side.tsv',r/'main-tubes.tsv',r/'main-mixed.tsv']:
 for l in f.read_text().splitlines():
  q=l.split('\t')
  if len(q)!=9 or not q[2].startswith('face'):continue
  n=q[1];vals=faces.get(n)
  if n.startswith('E/N3:'):
   m=re.search(r'plate ([\d.]+)x([\d.]+)x[\d.]+ bored ([\d.]+), patterned ([^ ]+) apart',n);W,H,D,d=map(float,m.groups());R=D/2;per=2*pi*R+4*R*asin(d/D)
   vals=[H*per/4,H*per/2,H*W,W*W-(pi*R**2+2*R**2*asin(d/D)+d*sqrt(R**2-d*d/4))]
  if not vals:continue
  y=float(q[3]);vs=sorted(set(vals),key=lambda a:abs(a-y));tol=max(1e-7,abs(y)*(.012 if q[7]=='false' else .00001))
  if abs(vs[0]-y)<tol and (len(vs)==1 or abs(vs[1]-y)>max(1e-7,8*abs(vs[0]-y))):rows.setdefault(n,{})[q[2]]=vs[0]
(r/'followup-independent.json').write_text(json.dumps(rows,indent=2))
