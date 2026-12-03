import os
from pathlib import Path
o=Path(os.environ['O'])
repo=Path.cwd()
tree=o/'harness'; src=tree/'app/src'; src.mkdir(exist_ok=True,parents=True)
for p in repo.iterdir():
    if p.name not in ['app','.git'] and not (tree/p.name).exists(): (tree/p.name).symlink_to(p)
for p in (repo/'app').iterdir():
    if p.name!='src' and not (tree/'app'/p.name).exists(): (tree/'app'/p.name).symlink_to(p)
for p in (repo/'app/src').iterdir():
    if p.name!='main.rs' and not (src/p.name).exists(): (src/p.name).symlink_to(p)
s=Path('app/src/main.rs').read_text().replace('//!','//')
(src/'harness.rs').write_text(s+'\ninclude!(concat!(env!("REVIEW_I_PROBES"), "/app_probes.rs"));\n')
h='include!(concat!(env!("REVIEW_I_PROBES"), "/../harness/app/src/harness.rs"));\n'
Path('app/tests/review_i_app.rs').write_text(h); (o/'probes/review_i_app.rs').write_text(h)
