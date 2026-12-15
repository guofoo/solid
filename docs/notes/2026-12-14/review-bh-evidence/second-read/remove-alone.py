from pathlib import Path
import os,subprocess,difflib
s=Path(os.environ['S'])
os.chdir(s/'private')
for title,file,remove,filters in [
 ('rule1','sketch_ui.rs','        if edit_gate::KEYS.contains(&key) && self.refuse_unchecked_edit(cx, edit_gate::Input::Key(key)) { return true; }\n',['edit_gate::tests::a_refusal_keeps_the_draft_in_hand']),
 ('rolled','edit_gate.rs',' || self.rolled_rows().contains(&id)',['edit_gate::tests::the_editor_takes','edit_gate::tests::no_figure','edit_gate::tests::a_rolled_back']),
 ('worker','dimension_edit.rs','        if self.s.edit_refusal(crate::edit_gate::Input::Field(visible_field)).is_some() {\n            return false;\n        }\n',['edit_gate::tests::the_editor_takes'])]:
    p=Path('app/src')/file
    src=p.read_text()
    assert src.count(remove)==1
    alt=src.replace(remove,'')
    (s/(title+'.diff')).write_text(''.join(difflib.unified_diff(src.splitlines(True),alt.splitlines(True),str(p),str(p))))
    try:
        p.write_text(alt)
        result=subprocess.run(['bash',s/'time-run',title,'cargo','test','--release','--offline','-p','solid','--bin','solid','--',*filters,'--nocapture'])
        output=(s/(title+'.out')).read_text()
        print(title,result.returncode,[x[:154] for x in output.splitlines() if x.startswith(('test result:', 'edit gate','error['))],flush=True)
        if 'test result:' not in output:break
    finally:p.write_text(src)
