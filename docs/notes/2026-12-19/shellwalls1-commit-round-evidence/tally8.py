import re,pathlib
with open('runs8.tsv','w')as out:
 def emit(*a):
  print(*a,sep='\t',file=out)
  print(*a)
 emit('run','exit','seconds','passed','failed','ignored')
 for line in open('times8'):
  name,status,sec=line.split()
  txt=pathlib.Path(name+'.log').read_text()
  rows=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',txt)
  if not rows:emit(name,status,sec,'-','-','-')
  else:emit(name,status,sec,*[sum(map(int,g)) for g in zip(*rows)])
