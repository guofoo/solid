from pathlib import Path
import os,subprocess,re,collections,ast,math
o=Path(__file__).resolve().parents[1]
d=o/'diag';p=d/'crates/engine/src/exact/measure.rs'
s=p.read_text()
if 'W_SADDLE_NODES' not in s:
 for a,q,kind in [('return Ok((c, c1, 0., miss));','c','fixed'),('Ok((x, rate, norm(sub(x, c)), miss))','x','moved')]:
  assert s.count(a)==1
  log='if std::env::var_os("W_SADDLE_NODES").is_some() {eprintln!("NODE '+kind+' {:?} {:.17e} {:?} {:?} {:?}",e.faces,t,c,'+q+',c1);}\n        '
  s=s.replace(a,log+a)
 p.write_text(s)
env=dict(os.environ,CARGO_BUILD_JOBS='6',W_SADDLE_NODES='1',W_TOPO='1')
with (o/'saddle-nodes-build.log').open('w') as f:
 subprocess.run(['cargo','build','--offline','--release','-p','solid-model','--example','review_w'],cwd=d,env=env,stdout=f,stderr=f,check=True)
for name in ['saddle-0','saddle-0.0001','cross-near-axis']:
 with (o/(name+'-nodes.log')).open('w') as f:
  subprocess.run([d/'target/release/examples/review_w',o/'parts'/(name+'.solid')],cwd=d,env=env,stdout=f,stderr=f,check=True)
 counts=collections.Counter(); extrema={};frac=collections.Counter()
 for ln in (o/(name+'-nodes.log')).read_text().splitlines():
  m=re.match(r'NODE (\w+) (\[.*?\]) (\S+) (\[.*?\]) (\[.*?\]) (\[.*?\])',ln)
  if not m:continue
  kind,faces,t,c,q,rate=m.groups()
  c,q,rate=map(ast.literal_eval,(c,q,rate))
  a,b,offset=(4,4,0.0001 if name=='saddle-0.0001' else 0.) if name.startswith('saddle') else (4,3,1e-5)
  if max(abs(math.hypot(c[1],c[2])-a),abs(math.hypot(c[0],c[2]-offset)-b))>1e-3:continue
  counts[kind]+=1
  if min(abs(c[0]),abs(c[1]),abs(q[0]),abs(q[1]))>1e-10:
   frac['tested']+=1
   if c[0]*c[1]*q[0]*q[1]<0:frac['quadrant changed']+=1
  if name=='saddle-0':
   def branch(x):return 1 if abs(x[0]-x[1])<abs(x[0]+x[1]) else -1
   frac['off saddle']+=min(abs(c[0]),abs(c[1]))>1e-8
   if min(abs(c[0]),abs(c[1]))>1e-8 and branch(c)!=branch(q):frac['other branch']+=1
  for typ,x in [('largest correction',math.dist(q,c)),('largest surface residual',max(abs(math.hypot(q[1],q[2])-a),abs(math.hypot(q[0],q[2]-offset)-b)))]:
   extrema[typ]=max(x,extrema.get(typ,0))
 print(name,counts,frac,extrema,flush=True)
