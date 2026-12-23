import os,shutil
from pathlib import Path
d=Path(os.environ["D"])/"kernel"
p=Path("vendor/csg_brep")
shutil.copytree(p,d,dirs_exist_ok=True)
(d/'Cargo.toml').write_text((p/'Cargo.toml').read_text().replace('../../../mp/',str((Path.cwd()/'../mp').resolve())+'/')+'\n[profile.release]\nincremental=true\n')
with (d/'Cargo.toml').open('a') as f:
 f.write('\n[patch.crates-io]\n'+Path('Cargo.toml').read_text().split('[patch.crates-io]')[1].split('[profile.dev]')[0].replace('../mp/',str((Path.cwd()/'../mp').resolve())+'/'))
