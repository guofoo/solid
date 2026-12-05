from pathlib import Path
import os,subprocess,json
r=Path(__file__).resolve().parents[1]; m=r/'mut';p=m/'crates/engine/src/sketch/solver.rs'
orig={p:p.read_text()};p.write_text(orig[p].replace('pub enum Constraint {','pub enum Constraint {\n    ReviewerOnly(u32),'))
try:
 for n in range(8):
  out=subprocess.run(['cargo','check','--release','--offline','-p','solid-model','--message-format=json'],cwd=m,stdout=subprocess.PIPE,text=True,env=dict(os.environ,CARGO_BUILD_JOBS='6'))
  rows=[json.loads(x) for x in out.stdout.splitlines() if x.startswith('{')]
  errors=[x['message'] for x in rows if x.get('reason')=='compiler-message' and x['message'].get('level')=='error']
  (r/'logs'/f'kind-{n}.log').write_text('\n'.join(e['rendered'] for e in errors))
  print(n,len(errors),flush=True)
  if any('trim/relations.rs' in e['rendered'] for e in errors):break
  todo={}
  for err in errors:
   if 'ReviewerOnly' not in err['message']: continue
   sp=next(s for s in err['spans'] if s['is_primary']);f=m/sp['file_name'];j=sp['line_start']-1;lines=f.read_text().splitlines(True); orig.setdefault(f,''.join(lines))
   if 'engine' not in f.parts:continue
   k=next(k for k in range(j,max(-1,j-5),-1) if 'match ' in lines[k] and '{' in lines[k])
   todo.setdefault(f,set()).add(k)
  if not todo:break
  for f,ks in todo.items():
   lines=f.read_text().splitlines(True)
   for k in sorted(ks,reverse=True):
    i=lines[k].index('{',lines[k].index('match '))+1
    lines[k]=lines[k][:i]+'\n            crate::Constraint::ReviewerOnly(_) => unreachable!(),\n'+lines[k][i:]
   f.write_text(''.join(lines))
finally:
 for f,s in orig.items():f.write_text(s)
