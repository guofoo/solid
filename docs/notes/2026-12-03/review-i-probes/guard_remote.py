from pathlib import Path
import os,subprocess
r=Path.cwd();o=Path(os.environ['O']);d=o/'guard-replica'
for section in ['app/src','crates','tools/remote/src']:
    f=d/section;f.parent.mkdir(parents=True,exist_ok=True)
    if not f.exists():f.symlink_to(r/section)
(d/'app/tests').mkdir(exist_ok=True);p=d/'tools/remote/tests';p.mkdir(exist_ok=True)
src=(o/'probes/guard_injected.rs').read_text()
(p/'review_i_guard.rs').write_text(src)
test=o/'probes/guard_harness.rs'
test.write_text('#[path="'+str(r/'crates/model/tests/support/temp_place.rs')+'"] mod temp_place;\n#[path="'+str(r/'app/src/tests/temp_places.rs')+'"] mod temp_places;\n')
exe=d/'guard'
subprocess.run(['rustc','--edition=2021','--test',test,'-o',exe],env={**os.environ,'CARGO_MANIFEST_DIR':str(d/'app')},check=True)
def run():
    return subprocess.run([exe,'temp_places::no_test_names_a_place_in_the_temporary_directory_itself','--exact','--nocapture'],text=True,capture_output=True)
x=run();print('only remote tests',x.returncode,x.stdout,x.stderr);assert x.returncode==0
(d/'app/tests/review_i_guard.rs').write_text(src)
y=run();print('same file also in app',y.returncode,y.stdout,y.stderr);assert y.returncode!=0 and 'app/tests/review_i_guard.rs' in y.stderr and 'tools/remote/tests/review_i_guard.rs' not in y.stderr
