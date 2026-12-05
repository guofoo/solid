from pathlib import Path
import os,subprocess
r=Path(__file__).resolve().parents[1];m=r/'mut';t=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
old=subprocess.check_output(['git','show','2551aba9:crates/model/src/document/sketch/trim.rs'],cwd=t,text=True)
old=old[old.index('        let round = ',old.index('    fn hand_on(')):old.index('        let Some(heir) = heir',old.index('    fn hand_on('))].replace('let heir = self.constraints','return self.constraints')
p=m/'crates/model/src/document/sketch/trim/relations.rs';original=p.read_text()
try:
 p.write_text(original.replace('        let has = |c: Constraint|','        if matches!(old,Curve::Line{..}) {\n'+old+'}\n        let has = |c: Constraint|',1))
 with (r/'logs/mutation-H-only-lines.log').open('w') as f:subprocess.run(['cargo','test','--release','--offline','-p','solid-model','--test','trim_meetings','neighbours::','--','--nocapture'],cwd=m,env=dict(os.environ,CARGO_BUILD_JOBS='6'),stdout=f,stderr=subprocess.STDOUT)
finally:p.write_text(original)
