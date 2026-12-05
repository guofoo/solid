from pathlib import Path
import subprocess,os,re
r=Path(__file__).resolve().parents[1];base=r/'mut'
t=Path('crates/model/src/document/sketch/trim.rs'); rel=t.with_suffix('')/'relations.rs';sol=Path('crates/engine/src/sketch/solver.rs')
clean={p:(base/p).read_text() for p in [t,rel,sol]}
old=subprocess.check_output(['git','show','84127167:'+str(sol)],text=True)
def once(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
def mutate(n):
 if n=='solver':
  s=clean[sol];s=once(s,'#[derive(Clone, Copy)]\nenum Handle',old[old.index('fn joints('):old.index('#[derive(Clone, Copy)]\nenum Handle')]+'#[derive(Clone, Copy)]\nenum Handle')
  a=s.index('            Tangent(a, b) => match');b=s.index('            TangentAt(a, b, p) =>',a)
  x=old.index('            Tangent(ca, cb) => match');y=old.index('            Equal(a, b) =>',x)
  return sol,s[:a]+old[x:y]+s[b:]
 if n=='span':
  s=clean[t]
  for a in [' && span.distance(xy) <= TIE',' && other_span.distance(xy) <= TIE {','                    .filter(|&xy| span.distance(xy) <= TIE && other_span.distance(xy) <= TIE)']:
   if a.startswith(' && span.d'):s=once(s,'tied(p, id, own)'+a,'tied(p, id, own)')
   else:s=once(s,a,' {' if a.endswith('{') else '')
  return t,s
 rules={'handon':(t,'self.hand_on(id, old, &name, reasons);','let _ = &name;'),'pattern':(t,'for line in ended {','for line in ended.into_iter().take(0) {'),'support':(rel,'PointOn(p, c) if *c == id => *c = containing','PointOn(p,c) if *c==id && !line && containing(self.point(*p)?).is_none() => {gone("support lost".into());continue;}\n                PointOn(p, c) if *c == id => *c = containing'),'weld':(t,'reasons.insert(k, format!("Point {removed} and Point {kept} met where the cut is and are now one point"));','let _ = k;'),'centreline':(t,'if id == other || self.datum_axis(other).is_some() {','if id == other || self.datum_axis(other).is_some() || self.is_construction(other) && !self.is_part_curve(other) {')}
 p,a,b=rules[n];return p,once(clean[p],a,b)
for n in ['solver','span','handon','pattern','support','weld','centreline']:
 p,s=mutate(n);(base/p).write_text(s)
 try:
  cmd=['cargo','test','--release','--offline','-p','solid-model','--no-fail-fast']
  for x in (['opens_as_main','trim_meetings'] if n=='solver' else ['trim_meetings','sketch_more']):cmd+=['--test',x]
  f=r/'logs'/('mut-'+n+'.log')
  with f.open('w') as out:res=subprocess.run(cmd,cwd=base,env=dict(os.environ,CARGO_BUILD_JOBS='6'),stdout=out,stderr=subprocess.STDOUT)
  print(n,res.returncode,re.findall(r'^test (\S+) \.\.\. FAILED$',f.read_text(),re.M),flush=True)
 finally:(base/p).write_text(clean[p])

