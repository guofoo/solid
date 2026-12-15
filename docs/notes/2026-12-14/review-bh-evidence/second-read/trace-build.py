from pathlib import Path
import os,subprocess,shutil
s=Path(os.environ['S'])
os.chdir(s/'private')
p=Path('app/src/actions.rs')
old=p.read_text()
try:
    at='                        if self.refuse_unchecked_edit(cx, edit_gate::Input::Click(tool))'
    assert old.count(at)==1
    new=old.replace(at,'                        eprintln!("BH tap point={point:?} tool={tool:?} double={double} closed={:?}",self.s.unchecked_editor());\n'+at)
    p.write_text(new)
    subprocess.run(['bash',s/'time-run','trace-build','cargo','build','--release','--offline','-p','solid'],check=True)
    (s/'trace').mkdir(exist_ok=True)
    shutil.copy2('target/release/solid',s/'trace/solid')
    shutil.copy2(Path(os.environ['W'])/'target/release/solid-remote',s/'trace/solid-remote')
finally:p.write_text(old)
