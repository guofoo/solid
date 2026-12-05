from ph_sweep import refs,ref,arr,vec,records,add,pt,direct,template,o
import re,sys
from math import dist
from itertools import product
from pathlib import Path
def write(w,path):
 records.clear()
 def p(v):return (20*v[0],10*v[1],w*v[2])
 vs={v:add("VERTEX_POINT('',"+ref(pt(p(v)))+")") for v in product(range(2),repeat=3)}
 ed={}
 def edge(v,z):
  k=tuple(sorted([v,z]));a,b=k
  if k not in ed:
   pa,pb=p(a),p(b);d=direct([(y-x)/dist(pa,pb) for x,y in zip(pa,pb)]);vv=add("VECTOR('',"+ref(d)+",1.)")
   c=add("LINE('',"+ref(pt(pa))+","+ref(vv)+")");ed[k]=add("EDGE_CURVE('',"+refs([vs[a],vs[b],c])[1:-1]+",.T.)")
  e=ed[k];return add("ORIENTED_EDGE('',*,*,"+ref(e)+","+('.T.' if v==a else '.F.')+")")
 faces=[]
 for j,h in product(range(3),range(2)):
  a=(j+1)%3;b=(j+2)%3
  def vertex(x,y):
   v=[0,0,0];v[j]=h;v[a]=x;v[b]=y;return tuple(v)
  net=arr([refs([pt(p(vertex(x,y))) for y in [0,1]]) for x in [0,1]])
  su=add("B_SPLINE_SURFACE_WITH_KNOTS('',1,1,"+net+",.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.)")
  V=[vertex(x,y) for x,y in [(0,0),(1,0),(1,1),(0,1)]]
  if not h:V.reverse()
  es=[edge(v,u) for v,u in zip(V,V[1:]+V[:1])];l=add("EDGE_LOOP('',"+refs(es)+")")
  bo=add("FACE_OUTER_BOUND('',"+ref(l)+",.T.)");faces.append(add("ADVANCED_FACE('',"+refs([bo])+","+ref(su)+","+('.T.' if h else '.F.')+")"))
 sh=add("CLOSED_SHELL('',"+refs(faces)+")");solid=add("MANIFOLD_SOLID_BREP('thin spline box',"+ref(sh)+")")
 tail=template[template.index('#54='):].replace('replay-cone','chart-box')
 tail=re.sub(r'#(\d+)',lambda m:ref(int(m[1])-53+solid),tail)
 path.write_text(template.split('DATA;')[0]+'DATA;\n'+''.join(ref(i)+'='+s+';\n' for i,s in enumerate(records,1))+tail)
if __name__=='__main__':
 import subprocess,json
 T=json.loads((o/'truth.json').read_text());ps=o/'parts'
 for w in [.2,.02,.002,.0011,.0009,.0004]:
  name='chart-'+str(w);path=o/'step'/(name+'.step');write(w,path)
  doc=ps/(name+'.solid')
  if not doc.exists():
   proc=subprocess.run([o/'diag/target/release/examples/save_import',path,doc],text=True,capture_output=True);print(name,proc.returncode,proc.stderr.strip(),flush=True)
   if proc.returncode:continue
  for X in [0,1e6,1e7]:
   n=name if X==0 else name+'-at-'+str(int(X));d=json.loads(doc.read_text());d['items'][0]['position'][0]=X
   if X:(ps/(n+'.solid')).write_text(json.dumps(d,indent=2))
   T[n]=dict(vol=200*w,area=2*(200+30*w),formula='20×10×'+str(w)+' stock, six bilinear STEP faces, moved to X='+str(X))
 (o/'truth.json').write_text(json.dumps(T,indent=2))
