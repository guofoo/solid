from pathlib import Path
import os,subprocess as sp,sys,hashlib
p=Path(os.environ['REVIEW']);root=p/'mut'
os.chdir(root)
names=['review_bq_saved_files','interpolated_lofts_and_exact_twins','carried_by_each_operation']
rows=[
('volume','digits',' + self.finish.volume','',0),
('area','digits',' + facets.finish.area','',0),
('size','digits','2. * (facets.sag[i] + sketch_miss.max(self.projected_miss)) + facets.finish.span[i]','0.',1),
('repeat','mesh_engine','picks.spread.repeat(before, *count);','',2),
('mirror','mesh_engine','if *keep { picks.spread.repeat(before, 2); }','',2),
('closure','shell','if !closed(shell) {','if false && !closed(shell) {',0),
('box','finish','Ok((body, !parallel_box))','Ok((body, true))',3)]
for tag,stem,old,new,n in rows:
 path=Path('crates/engine/src')/(stem+'.rs')
 orig=path.read_text()
 assert orig.count(old)==1
 args=['-p','solid','--bin','solid','--','--exact','mass_properties::about::'+names[n],'--nocapture'] if n<3 else ['-p','solid-engine','--test','facet_table','--','--nocapture']
 try:
  path.write_text(orig.replace(old,new))
  result=sp.call(['bash',p/'timed.sh','out-'+tag,'cargo','test','--release','--offline']+args)
 finally:
  path.write_text(orig)
 assert path.read_text()==orig
 print(tag,result,hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
