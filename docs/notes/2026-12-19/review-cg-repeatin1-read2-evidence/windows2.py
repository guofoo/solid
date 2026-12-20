from pathlib import Path
rows=[]
for f in Path().glob('win2-*.txt'):
 s=f.read_text().splitlines()
 for t in s:
  if t.startswith('START '):
   _,case,pid,path=t.split()
   assert 'GONE '+pid+' 0' in s and 'QUIT '+pid+' {"ok":1}' in s
   rows.append((int(pid),case,Path(path).name,f.name))
for row in sorted(rows):print(*row)
print(len(rows))
