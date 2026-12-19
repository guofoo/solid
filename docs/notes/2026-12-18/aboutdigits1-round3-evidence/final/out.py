from pathlib import Path
import os,sys,subprocess as sp
p=Path(os.environ['REPORT'])
assert sp.check_output(['git','branch','--show-current'],text=True).strip()=='aboutdigits1'
def clean():assert not sp.check_output(['git','status','--porcelain'])
clean()
app="app/src/"
e="crates/engine/src/"
m=app+"mass_properties.rs"
f="mass_properties::about::digits::"
r="refresh::tests::bar_answers::"
cases=[
('weld',e+'shell/closure.rs',None,None,'shell::seams::closure_belongs_to_the_triangles'),
('range',e+'shell.rs','if !crate::exact::supported_length(thickness)','if false','mass_properties::about::walls::outside_the_shell_range'),
('step',e+'digits.rs','doubt_step(self.error) < span','shown_step(self.error) < span',f+'slit_centres_and_doubt_below_display_precision'),
('span',m,'mesh.shown_span([x,y,z])','(0..3).map(|j| world[i][j].abs()*self.size[j].value).sum()',f+'oblique_support_planes'),
('exact',m,'(!mesh.exact).then(|| mesh.clone())','Some(mesh.clone())',f+'slit_centres_and_doubt_below_display_precision'),
('size',m,'measure_text(side, None).unwrap_or_else(|| "—"','measure_text(side, None).unwrap_or_else(|| "unavailable"',f+'each_side_keeps_only_positive_digits'),
('dash',m,'v.unwrap_or_else(|| "—"','v.unwrap_or_else(|| "unavailable"',f+'mixed_centre_fits_slot'),
('fit',app+'layout.rs','mass_note := PropertyNote{visible: false padding: Inset{top: 3 bottom: 3}}','mass_note := PropertyNote{visible: false}',f+'mixed_centre_fits_slot'),
('edge',app+'parts.rs','crate::fields::edge_length(edge.length, pick.details.approximate)','format!("{qualifier}{} mm", show_number(edge.length))',f+'tiny_edge_and_total'),
('sum',app+'parts.rs','let Some(figure) = crate::fields::measure_text(measure, None)','let Some(figure) = (if noun=="edge"{ Some(show_number(total)) }else{crate::fields::measure_text(measure, None)})',f+'tiny_edge_and_total'),
('measure',app+'measurement.rs',None,None,'measurement::tests::first_measure_pick_does_not_report_zero_length'),
('bar',app+'health.rs',None,None,r+'several_failed_rows_name_the_measured_stock')]
for tag,file,old,new,test in cases:
 if len(sys.argv)>1 and tag not in sys.argv[1:]:continue
 path=Path(file);orig=path.read_text()
 if old is None:
  changed=sp.check_output(['git','show','3c953d5b:'+file],text=True)
 else:
  assert orig.count(old)==1,tag
  changed=orig.replace(old,new)
 target=['solid-engine','--lib'] if tag=='weld' else ['solid','--bin','solid']
 try:
  path.write_text(changed)
  name='r3-out-'+tag
  code=sp.call(['bash',p/'run-stage.sh',name,'cargo','test','--release','--offline','-p',*target,'--','--exact',test,'--nocapture'],stdout=sp.DEVNULL)
 finally:path.write_text(orig)
 clean()
 s=(p/(name+'.out')).read_text()
 print(tag,code,s[s.find('panicked at'):][:230],flush=True)
 assert code==101 and '1 failed' in s and 'panicked at' in s,tag
