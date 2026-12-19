from pathlib import Path
import os,subprocess
p=Path(os.environ['R'])
for rev,name in [('7f9ee8b8','oldgap'),('6d65471f','newgap')]:
 text=subprocess.check_output(['git','show',rev+':vendor/csg_brep_model/src/query.rs'],text=True)
 t=text[text.index('pub(crate) fn trim_gap('):].split('\n}',1)[0]+'\n}\n'
 t=t.replace('fn trim_gap(',f'fn {name}(').replace('c3.evaluate_point(k, ','at_curve(').replace('    let ivl3 =','    let at_curve=|t|{ CALLS.with(|x|x.set(x.get()+1));c3.evaluate_point(k,t) };\n    let ivl3 =')
 (p/(name+'.rs')).write_text(t)
