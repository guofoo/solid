import os,sys
from pathlib import Path
root=Path(os.environ['REVIEW'])
src=Path.cwd()
copy=root/'copy'
mode=sys.argv[1]
paths=['app/src/parts.rs','app/src/finish.rs','app/src/refresh.rs','crates/model/src/document/finish_edges.rs','app/src/finish/reach_table.rs']
for name in paths:
    (copy/name).write_bytes((src/name).read_bytes())
def replace(path,before,after):
    file=copy/paths[path]
    text=file.read_text()
    assert text.count(before)==1,before
    file.write_text(text.replace(before,after))
if mode=='before':
    replace(0,'let reach = self.finish_reach().filter(|(_, reach)| reach.runs_on());','let reach = self.finish_reach().filter(|_| false);')
elif mode=='receipt':
    replace(1,'match pending.reach.filter(solid_model::FinishReach::runs_on)','match pending.reach.filter(|_| false)')
elif mode=='refresh':
    replace(2,'        self.refresh_edges_said(cx);\n        let guide','        let guide')
elif mode=='unknown':
    replace(2,'if let Some((revision, receipt)) = self.s.unsaid_run() {','if let Some((revision, receipt)) = self.s.unsaid_run().filter(|_| false) {')
    replace(3,'FinishAnswer::Approximate => return unknown("on an approximate body".into()),','FinishAnswer::Approximate => input.and_then(|mesh| FinishReach::on(mesh, &found)),')
    replace(3,'FinishAnswer::Failed => return unknown(format!("while {} fails", self.name)),','FinishAnswer::Failed => input.and_then(|mesh| FinishReach::on(mesh, &found)),')
elif mode=='extra':
    with (copy/paths[4]).open('a') as out:
        for part in sys.argv[2:]:out.write('\n'+(root/part).read_text())
else:assert mode=='restore'
