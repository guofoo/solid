from pathlib import Path
import shutil,subprocess,json
o=Path(__file__).resolve().parents[1];parts=o/'designer';parts.mkdir(exist_ok=True)
src=Path('/Users/edwardtan/git/solid-new/docs/notes')
sets=[('2026-12-04/by-hand-9','block-built',[2,3,4,7,8,9,10,11,12,13,14]),('2026-12-04/by-hand-9','bushing-built',[2,3,6,7,8,11,12,13]),('2026-12-04/by-hand-9','lever-built',[2,5,8,9,10,13,14]),('2026-12-04/by-hand-9','bushing-changed',[6,13]),('2026-12-04/by-hand-9','block-changed',[14]),('2026-12-04/by-hand-9','lever-changed',[10,13,14]),('2026-12-04/by-hand-9','plate-repaired',[14]),('2026-12-03/by-hand-8','sheave-built',[2,5,10,12,13,14]),('2026-12-03/by-hand-8','clamp-built',[2,5,10,11,12]),('2026-12-03/by-hand-8','bracket',[7,14,9,12,13])]
with (o/'designer.tsv').open('w') as f:
 for day,name,ids in sets:
  source=src/day/'parts'/(name+'.solid')
  if not source.exists():print('NO_SOURCE',source,file=f,flush=True);continue
  p=parts/source.name;shutil.copyfile(source,p)
  for id in ids:
   oline=subprocess.run([o/'display',str(p)+'#'+str(id)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
   f.write(oline.stdout);f.flush()
