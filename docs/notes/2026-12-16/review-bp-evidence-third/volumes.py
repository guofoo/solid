from pathlib import Path
import os,subprocess as sp,json,sys,collections,re
r=Path(os.environ['REVIEW']);e=Path(os.environ['ENG'])
files=(e/'files').read_text().splitlines()
def collect():
 sources=list(r.glob('*.solid'))+[p for p in r.glob('*/*.solid') if p.parent.name not in ('control','old','cuts','tag')]
 own={}
 examples={}
 for p in sorted(sources):
  by=p.read_bytes()
  if not by:continue
  own.setdefault(by,str(p))
  examples[str(p)]=own[by]
 print('sources',len(sources),'unique',len(own),'engineer',len(files),'overlap',len(set(own)&{Path(p).read_bytes() for p in files}),flush=True)
 (r/'alias.json').write_text(json.dumps(examples,indent=1))
 (r/'volume-list').write_text('\n'.join(files+list(own.values()))+'\n')
def run():
 code=(e/'volumecheck.rs').read_text().replace('let d = Document::from_json(&fs::read_to_string(path).unwrap()).unwrap_or_else(|e| panic!("{path}: {e}"));','let d = match Document::from_json(&fs::read_to_string(path).unwrap()){Ok(d)=>d,Err(e)=>{println!("VOLUME {path} REFUSED {e}");continue}};')
 for label,tree in [('head',r/'cuts'),('main',r/'control'),('tag',r/'old/tag')]:
  p=tree/'crates/model/tests/bp_parts.rs'
  assert not p.exists()
  try:
   p.write_text(code)
   sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run "$1" cargo test --release --offline -p solid-model --test bp_parts -- --nocapture','x','vol-'+label],cwd=tree,env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),VOLUME_LIST=str(r/'volume-list')),check=True)
  finally:
   assert p.read_text()==code;p.rename(r/('vol-'+label+'.rs'))
def inspect():
 def read(path):
  return dict(re.findall(r'VOLUME (.*?) (\[.*|REFUSED .*)',path.read_text()))
 v=[read(r/('vol-'+x+'.out')) for x in ['head','main','tag']]
 alias=json.loads((r/'alias.json').read_text())
 for d,name in zip(v,['trial','main','tag']):
  other=read(e/('parts-'+name+'.out'))
  print(name,len(d),len(other),'old same',sum(d.get(f)==other.get(f) and f in d for f in files),'refused',sum(t.startswith('REFUSED') for t in d.values()))
 for p in (r/'volume-list').read_text().splitlines():
  vals=[x.get(p,'NO RESULT') for x in v]
  if len(set(vals))!=1 or 'NO RESULT' in vals:
   print('DIFFERENCE',Path(p).relative_to(r) if Path(p).is_relative_to(r) else p,vals)
 for key in ['hit-head-bogus-in.solid','hit-head-ok-in.solid','hit-head-absent-in.solid','more-triple/saved.solid','drawings/rim-after.solid','drawings/end-after.solid']:
  a=alias.get(str(r/key));print(key,[x.get(a) for x in v])
if len(sys.argv)==1:collect();run()
inspect()
