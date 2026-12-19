from pathlib import Path
import os,subprocess as sp,json,re,sys
root=Path(os.environ['REVIEW'])
prior=Path(os.environ['THIRD'])
def gather():
 old=(prior/'volume-list').read_text().splitlines()
 assert len(old)==269
 own=sorted(list(root.glob('*.solid'))+[p for p in root.glob('*/*.solid') if p.parent.name not in ('control','old','cuts','tag','drawings','mp')])
 cases={};ref={}
 for p in own:
  if not p.stat().st_size:continue
  cases.setdefault(p.read_bytes(),str(p));ref[str(p.relative_to(root))]=cases[p.read_bytes()]
 print('round three',len(set(Path(p).read_bytes() for p in old)),'current',len(cases),'union',len(set(cases.keys())|{Path(p).read_bytes() for p in old}),'paths',len(own),flush=True)
 (root/'parts-index.json').write_text(json.dumps(ref,indent=1));(root/'parts-list').write_text('\n'.join(old+list(cases.values()))+'\n')
def run():
 code=(prior/'vol-head.rs').read_text().replace('v.failure.is_some(),','v.failure.is_some(), v.waiting_for,')
 for name,tree in [('head',root/'cuts'),('main',prior/'control'),('tag',prior/'old/tag')]:
  p=tree/'crates/model/tests/bp4_parts.rs'
  assert not p.exists()
  try:
   p.write_text(code)
   sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run "$1" cargo test --release --offline -p solid-model --test bp4_parts -- --nocapture','review','parts-'+name],cwd=tree,env=dict(os.environ,VOLUME_LIST=str(root/'parts-list'),CARGO_TARGET_DIR=str(tree/'target')),check=True)
  finally:
   assert p.read_text()==code;p.rename(root/('parts-'+name+'.rs'))
def analyze():
 files=(root/'parts-list').read_text().splitlines()
 ref=json.loads((root/'parts-index.json').read_text())
 runs=[dict(re.findall(r'VOLUME (.*?) (\[.*|REFUSED .*)',(root/('parts-'+a+'.out')).read_text())) for a in ['head','main','tag']]
 print('results',len(files),[len(r) for r in runs])
 for k,r in enumerate(runs):
  for f in files:
   assert f in r,f
   if r[f].startswith('REFUSED'):print('REFUSED',k,f,r[f])
 for index,f in enumerate(files):
  pieces=[r[f] for r in runs]
  if len(set(pieces))>1:print('DIFF',index,f,pieces)
 for key,src in ref.items():
  if key.startswith('base-rec-') and key.endswith('-input.solid'):to=key.replace('base-','head-',1)
  elif key.startswith('kind-base-') and key.endswith('-input.solid'):to=key.replace('base-','head-',1)
  else:continue
  dest=ref[to]
  for r in runs:
   if r[src]!=r[dest]:print('BADPAIR',key,src,dest)
  for other in (key,to):
   for suffix in ('/saved.solid','-back/second.solid'):
    if other[:-12]+suffix in ref:
     x=ref[other[:-12]+suffix]
     if runs[0][src]!=runs[0][x]:print('BADREOPEN',other)
  print('PAIR',key,runs[0][src])
if len(sys.argv)==1:gather();run()
analyze()
