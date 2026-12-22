from analyze import *
for file in sorted(list(S.glob('local*-*.out'))+list(S.glob('all*-*.out'))):
 print(file.name,*[(r[2],r[10],r[4][:10]) for r in parse(file.stem)])
