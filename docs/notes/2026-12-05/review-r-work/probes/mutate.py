"""Restore the pre-visit5 unconditional selection restore inside an independent source archive."""
from pathlib import Path
from mw import ROOT,OUT
import subprocess,os,tarfile
scratch=OUT/'mutant';src=scratch/'src';src.mkdir(parents=True,exist_ok=True)
# Both ordinary crates and the vendored kernel use the checkout alongside the workspace.
if not (scratch/'mp').exists(): (scratch/'mp').symlink_to((ROOT/'../mp').resolve(),target_is_directory=True)
archive=scratch/'candidate.tar'
subprocess.run(['git','archive','-o',str(archive),'HEAD'],cwd=ROOT,check=True)
with tarfile.open(archive) as ar: ar.extractall(src)
edit=src/'app/src/visit.rs';code=edit.read_text()
old='Some(if shown { before.clone() } else { PickState { document: self.doc.identity(), ..Default::default() } })'
assert code.count(old)==1;edit.write_text(code.replace(old,'let _ = shown;\n        Some(before.clone())'))
env=dict(os.environ,CARGO_BUILD_JOBS='6',MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
result=subprocess.run(['cargo','test','--release','--offline','-p','solid','--bin','solid','--','--exact','visit::tests::every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected','--test-threads=1'],cwd=src,env=env)
print('MUTANT EXIT',result.returncode,flush=True)

