from pathlib import Path
import os,subprocess as sp,sys
p=Path(os.environ['REPORT'])
assert sp.check_output(['git','branch','--show-current'],text=True).strip()=='aboutdigits1'
def clean():
 assert not sp.check_output(['git','status','--porcelain'])
clean()
t=[
('volume','digits.rs',' + self.finish.volume','', 'review_bq_saved_files','BFillet V '),
('area','digits.rs',' + facets.finish.area','', 'review_bq_saved_files','BFillet A '),
('size','digits.rs','2. * (facets.sag[i] + sketch_miss.max(self.projected_miss)) + facets.finish.span[i]','0.', 'interpolated_lofts_and_exact_twins','R2Stock X '),
('carry','finish_spread.rs','self.volume += (self.volume - before.volume) * f64::from(count - 1);','', 'carried_by_each_operation','carryFPattern carry V '),
('closed','shell.rs','if !closed(shell) {','if false && !closed(shell) {','review_bq_saved_files','BShell accepted open result')]
for key,filename,src,sub,test,needle in t:
 if len(sys.argv)>1 and key not in sys.argv[1:]: continue
 f=Path('crates/engine/src')/filename
 orig=f.read_text()
 assert orig.count(src)==1,key
 try:
  f.write_text(orig.replace(src,sub))
  tag='out-'+key
  code=sp.call(['bash',p/'run-stage.sh',tag,'cargo','test','--release','--offline','-p','solid','--bin','solid','--','--exact','mass_properties::about::'+test,'--nocapture'])
 finally:
  f.write_text(orig)
 clean()
 lines=(p/(tag+'.out')).read_text()
 print(key,code,[l for l in lines.splitlines() if needle in l],flush=True)
 assert code==101 and needle in lines,key
