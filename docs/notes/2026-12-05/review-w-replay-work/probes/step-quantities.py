from pathlib import Path
import sys,json,math,subprocess,os,shutil,collections
r=Path(__file__).resolve().parents[1];d=r/'step-gate';dbdir=Path('crates/engine/tests/step_readback').resolve();sys.path.insert(0,str(dbdir));import check
from geometry import sub,cross,dot,norm
class Values(tuple):
 def __add__(self,v):
  if v==0:return self
  return Values(a+b for a,b in zip(self,v))
 __radd__=__add__
 def __mul__(self,v):return Values(x*v for x in self)
 __rmul__=__mul__
def primitive(s,u,v,o):
 au=s.kind=='spline' and s.periodic_v
 if au:base=s.spline.u.lo;breaks=s.spline.u.breaks
 elif s.kind=='spline':base=s.base;breaks=s.spline.v.breaks
 elif s.kind=='CONICAL_SURFACE':base=-s.args[0]/math.tan(s.args[1]);breaks=[]
 else:base=s.base;breaks=[]
 value=Values([0]*4);area=0
 for a,b in check.intervals(base,u if au else v,breaks):
  # For a plane S is affine and its normal constant; two Gauss samples integrate all quadratic first-moment fluxes exactly.
  rule=[(.5-.5/math.sqrt(3),.5),(.5+.5/math.sqrt(3),.5)] if s.kind=='PLANE' else check.GAUSS
  for t,w in rule:
   p,du,dv=s.at(a+(b-a)*t,v) if au else s.at(u,a+(b-a)*t);n=cross(du,dv);p=sub(p,o);q=w*(b-a)
   area+=q*norm(n);value+=q*Values([dot(p,n)/3]+[p[i]**2*n[i]/2 for i in range(3)])
 return area,value
check.primitive=primitive
def result(path):
 db=check.File(path);results=[]
 for i in db.solids:
  row=db.entities[i]
  if 'MANIFOLD_SOLID_BREP' in row:name,outer=row['MANIFOLD_SOLID_BREP'];shells=[(outer,1)]
  else:
   name,outer,voids=row['BREP_WITH_VOIDS'];shells=[(outer,1)]+[(db.get(v,'ORIENTED_CLOSED_SHELL')[2],-1) for v in voids]
  vec=[0]*4;areas=[];good=True
  for sh,sgn in shells:
   edges={};uses=collections.Counter();faces=db.get(sh,'CLOSED_SHELL')[1];bound=db.get(faces[0],'ADVANCED_FACE')[1][0];first=check.loop_edges(db,bound,edges)[0][0];o=db.vertex(edges[first].a)
   for face in faces:
    a,vals=check.measure_face(db,face,edges,uses,o);areas.append(a)
    if not isinstance(vals,Values):
     s=check.Surface(db,db.get(face,'ADVANCED_FACE')[2])
     if s.kind=='TOROIDAL_SURFACE' or (s.kind=='SPHERICAL_SURFACE' and abs(a-4*math.pi*s.args[0]**2)<1e-8):
      # Full surface. Its contribution expressed with the coordinate-squared divergence field includes the separate origin term.
      p=sub(s.o,o);vals=Values([vals]+[vals*p[j] for j in range(3)])
     else:good=False;vals=Values([vals,0,0,0])
    vec[0]+=sgn*vals[0]
    for j in range(3):vec[j+1]+=sgn*(vals[j+1]+vals[0]*o[j])
   assert all(uses[e,True]==uses[e,False]==1 for e in edges)
  res=dict(v=vec[0],area=math.fsum(areas),faces=areas)
  if good:res.update(zip('xyz',[q/vec[0] for q in vec[1:]]))
  results.append((name,res))
 return results
if __name__=='__main__':
 group=r/'gate-step-raw.json';results=json.loads(group.read_text()) if group.exists() else {}
 for row in (r/'gate.list').read_text().splitlines():
  key,file,id,*_=row.split('\t');p=Path(file);dest=d/(key.replace('/','~')+'-'+id+'.solid');target=dest.with_suffix('.step')
  if 'handle-and-funnel' in key:key+='#'+id
  if key in results:continue
  doc=json.loads(p.read_text());it=next(i for i in doc['items'] if str(i['id'])==id);wanted=it['name'];doc['items']=[i for i in doc['items'] if i['id']<=int(id)]
  dest.write_text(json.dumps(doc))
  if not target.exists():
   z=subprocess.run([Path('target/release/solid').resolve(),'--export-step',target,dest],cwd=d,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(r/'data'),SOLID_LOCK_DIR=str(r/'locks')),capture_output=True,text=True)
   if z.returncode:print(key,'export unavailable',z.stderr[-110:],flush=True);continue
  try:
   solids=result(target);matches=[s for n,s in solids if wanted==n]
   if len(matches)==1:res=matches[0]
   elif len(solids)==1:res=solids[0][1]
   else:raise ValueError(('multi-solid export',[n for n,s in solids]))
   results[key]=res;group.write_text(json.dumps(results,indent=2));print(key,res['v'],res['area'],len(res['faces']),flush=True)
  except Exception as e:print(key,'independent integration unavailable',repr(e)[:190],flush=True)
