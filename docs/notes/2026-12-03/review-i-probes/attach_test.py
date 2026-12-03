from pathlib import Path
import os,sys
o=Path(os.environ['O']); rel=Path(sys.argv[1]); name=sys.argv[2]; repo=Path.cwd()
for depth in range(1,len(rel.parts)):
    sub=Path(*rel.parts[:depth]); p=o/'harness'/sub
    if p.is_symlink():
        p.unlink(); p.mkdir()
        for x in (repo/sub).iterdir(): (p/x.name).symlink_to(x)
p=o/'harness'/rel
if p.is_symlink(): p.unlink()
p.write_text((repo/rel).read_text()+f'\ninclude!(concat!(env!("REVIEW_I_PROBES"), "/{name}"));\n')
