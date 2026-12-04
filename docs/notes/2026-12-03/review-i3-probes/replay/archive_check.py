import os,subprocess
from pathlib import Path
p=Path(os.environ['O'])/'probes2'
pairs={
'app/tests/review_i2_app.rs':'review_i2_app.rs',
'crates/model/tests/review_i2_branch.rs':'replace_branches.rs',
'crates/model/tests/review_i2_delete.rs':'review_i2_delete.rs',
'crates/model/tests/review_i2_endpoint.rs':'edge_end_delete.rs',
'crates/model/tests/review_i2_more_delete.rs':'more_delete.rs',
'crates/model/tests/review_i2_radial.rs':'radial_legacy.rs',
'crates/model/tests/review_i2_source.rs':'source_retarget.rs',
}
root=Path.cwd().resolve();assert root.name=='reviewB'
head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert head=='2906065b0277ce51f26d5a57b12fbaa49d6dfda5'
untracked=set(subprocess.check_output(['git','ls-files','--others','--exclude-standard'],text=True).splitlines())
assert untracked==set(pairs),(untracked,pairs)
for path,copy in pairs.items():assert Path(path).read_bytes()==(p/copy).read_bytes(),path
for path,copy in pairs.items():
    Path(path).unlink()
    print('archived',path,'as',copy)
print('review revision',head)
assert subprocess.check_output(['git','status','--porcelain'])==b''
print('git status clean')

