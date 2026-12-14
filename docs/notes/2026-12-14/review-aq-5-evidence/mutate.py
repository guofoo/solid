from pathlib import Path
import os,sys,difflib
p=Path(os.environ['P']); v=Path(os.environ['V']); kind=sys.argv[1]
cases={
'b1':[('crates/engine/src/bindings/sketch.rs','refs.built_profile(&g)?','refs.profile(&g)?')],
'readout':[('app/src/combine.rs','super::features::read_warning(profile)','super::features::extrude_warning(profile)')],
'summary':[('app/src/features.rs','if let Some(warning) = read_warning(&profile) {','if let Some(warning) = extrude_warning(&profile) {')],
'state':[('app/src/dimensions.rs','doc.sketch_buildable_as_read(id).err()?;\n    features::read_warning(&doc.profile_of(id)?)','doc.sketch_buildable(id).err()?;\n    features::extrude_warning(&doc.profile_of(id)?)')],
'fill':[('crates/engine/src/sketch.rs',s,s.replace('AsRead','AtZero')) for s in ['let simple = profile.simple_outlines_judged(&|| false, Judge::AsRead);','match outline.anchored_contour(anchors, true, Judge::AsRead, &|| false) {','retraced |= outline.retraces(Judge::AsRead, &|| false)?;']],
'b6':[('crates/engine/src/sketch/solver.rs','check_endpoints(id, curve, pair_zero,','check_endpoints(id, curve, |_,_| ends_zero,')],
'bare':[('crates/engine/src/sketch/solver.rs','check_endpoints(id, curve, pair_zero,','check_endpoints(id, curve, |_,_| if at_rest {0.} else {ends_zero},')],
}
assert Path.cwd()==v/'private'
diff=''
for f in {a[0] for lst in cases.values() for a in lst}:
 orig=s=(p/f).read_text()
 for rel,t,u in cases.get(kind,[]):
  if rel==f:
   assert s.count(t)==(2 if kind=='b1' else 1),(kind,t,s.count(t))
   s=s.replace(t,u)
 if Path(f).read_text()!=s:Path(f).write_text(s)
 diff+=''.join(difflib.unified_diff(orig.splitlines(True),s.splitlines(True),f,f))
if kind!='restore':
 assert diff
 (v/(kind+'.diff')).write_text(diff)
