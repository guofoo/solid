from pathlib import Path
import csv,re
p=Path(__file__).parent
with open(p/'runstats.tsv','w') as f:
 w=csv.writer(f,delimiter='\t')
 w.writerow(['date','name','exit','wall_s','cpu_s','passed','failed','ignored','rows','command'])
 for row in csv.reader(open(p/'runs.tsv'),delimiter='\t'):
  t,name,code,wall,cpu,cmd=row
  data=(p/(name+'.out')).read_text()
  matched=re.findall(r'^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored;',data,re.M)
  count=[sum(int(a[i]) for a in matched) for i in range(3)]
  rows=len(re.findall('^(?:DATA|REUSE)\t',data,re.M))
  if name.startswith('gate'):rows=re.search('volumes: (\d+) bodies',data)[1]
  if name=='side':rows=6
  if name=='torusHand':rows=48
  if name=='finalmodel':rows=630
  if name.startswith('grid') and code=='0':rows=630
  w.writerow([t,name,code,wall,cpu,*count,rows,cmd])
  print(t[11:19],name,code,wall,*count,rows)
