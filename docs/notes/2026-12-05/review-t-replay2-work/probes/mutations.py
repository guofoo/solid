import os,re,subprocess as sp
from pathlib import Path
r=Path(__file__).resolve().parents[1];root=r/'mut';env=dict(os.environ,CARGO_BUILD_JOBS='6');t=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
def run(name,args):
 with (r/'logs'/('mutation-'+name+'.log')).open('w') as f:
  rc=sp.call(['cargo',*args],cwd=root,env=env,stdout=f,stderr=sp.STDOUT)
 print(name,rc,flush=True)
def test(name,path,change,selection):
 p=root/path;orig=p.read_text();new=change(orig);assert new!=orig
 try:
  p.write_text(new);run(name,['test','--release','--offline','-p','solid-model','--test','trim_meetings',selection,'--','--nocapture'])
 finally:p.write_text(orig)
holds='crates/model/src/document/sketch/holds.rs';rel='crates/model/src/document/sketch/trim/relations.rs'
test('F',holds,lambda s:s.replace('let mut said = Vec::new();','let mut said = Vec::new(); return said;'),'holds_table::')
test('G',rel,lambda s:re.sub(r'TangentAt\(_, _, p\) if !whole => \{.*?\n            \}', 'TangentAt(..) if !whole => Fate::Stays,',s,flags=re.S),'fates_table::')
prior=sp.check_output(['git','show','2551aba9:crates/model/src/document/sketch/trim.rs'],cwd=t,text=True)
old=prior[prior.index('        let round = ',prior.index('    fn hand_on(')):prior.index('        let Some(heir) = heir',prior.index('    fn hand_on('))].replace('let heir = self.constraints','self.constraints').rstrip().removesuffix(';')
test('H',rel,lambda s:s[:s.index('        let has =',s.index('fn heir('))]+old+'\n'+s[s.index('    }\n',s.index('ok.then_some(k)')):],'neighbours::')
