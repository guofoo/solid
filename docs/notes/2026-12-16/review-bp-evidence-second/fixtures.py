from pathlib import Path
import os,hashlib
root=Path(os.environ['REVIEW'])
files={}
for path in sorted(root.glob('*/*.solid')):
 if path.parent.name in ['control','cuts','mp']:continue
 files.setdefault(path.read_bytes(),[]).append(str(path.relative_to(root)))
(root/'files').write_text(''.join(paths[0]+'\n' for paths in files.values()))
(root/'mapping').write_text(''.join(' '.join(paths)+'\n' for paths in files.values()))
print(sum(map(len,files.values())),len(files))
