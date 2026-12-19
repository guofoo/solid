from pathlib import Path
import os,subprocess as sp
r=Path(os.environ['R'])
if not (r/'mp').exists(): (r/'mp').symlink_to(Path('../mp').resolve(),target_is_directory=True)
for name,sha in [('main','8e1ce532'),('head','20074c36'),('out','20074c36')]:
 p=r/name
 p.mkdir()
 proc=sp.Popen(['git','archive',sha,'app','crates','Cargo.toml','Cargo.lock','vendor','tools','resources','demos'] if Path('resources').exists() else ['git','archive',sha,'app','crates','Cargo.toml','Cargo.lock','vendor','tools','demos'],stdout=sp.PIPE)
 sp.run(['tar','-x','-C',p],stdin=proc.stdout,check=True)
 assert proc.wait()==0
