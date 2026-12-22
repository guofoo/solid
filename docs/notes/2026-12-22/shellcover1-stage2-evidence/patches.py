from pathlib import Path
import difflib,sys
p=Path(__file__).parent
for trial in ['Frame','Count','Opening']:
 with open(p/(trial+'.patch'),'w') as f:
  def emit(name,a,b):
   assert a!=b
   f.writelines(difflib.unified_diff(a.splitlines(True),b.splitlines(True),'a/'+str(name),'b/'+str(name)))
  e=Path("crates/engine/src")
  m=e/'mesh_engine.rs';s=m.read_text()
  if trial=='Frame':
   start=s.index('            let bounds = input.bounding_box();',s.index('crate::shell::check_resolution'))
   end=s.index('            let (source, input) =',start)
   emit(m,s,s[:start]+'            let origin = [0_f64; 3];\n'+s[end:])
  if trial=='Count':
   b=''.join(l for l in s.splitlines(True) if 'count_moves(graph, engine, &mut picks.spread, &[(source, placement_matrix(' not in l or 'rotate' in l)
   assert len(s.splitlines())-len(b.splitlines())==2
   emit(m,s,b)
  if trial=='Opening':
   for name in (e/'exact/recipe.rs',m):
    a=name.read_text();emit(name,a,''.join(l for l in a.splitlines(True) if 'crate::shell::aperture::check(' not in l))
   name=e/'shell/direct/mod.rs';a=name.read_text();emit(name,a,a.replace('return Err(super::aperture::covered());','return Ok(None);'))
