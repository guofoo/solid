from pathlib import Path
import csv,os,re
D=Path(os.environ['D'])
with (D/'runs.tsv').open('w') as out:
 w=csv.writer(out,delimiter='\t',lineterminator='\n')
 w.writerow('run start exit dateSeconds real user sys pass fail ignored rows command'.split())
 total=0
 for a,b in zip((D/'starts.tsv').read_text().splitlines(),(D/'ends.tsv').read_text().splitlines()):
  name,start,cmd=a.split('\t')
  n,status,duration,times=b.split('\t')
  assert name==n
  r,u,s=times.split()[1::2]
  txt=(D/(n+'.out')).read_text()
  counts=[sum(map(int,re.findall(r'^test result: .*?([0-9]+) '+t,txt,re.M))) for t in ['passed','failed','ignored']]
  rows=len(re.findall('^(?:CHECK|TRACK|ROW|MIN|ONE)\s',txt,re.M))
  if 'volumes' in n:rows=39
  elif 'step' in n:rows=600
  if n not in ['Kkernel','Kfacade','Ffacade','Kvolumes','Fvolumes','Kstep','Fstep']:total+=float(u)+float(s)
  w.writerow([name,start,status,duration,r,u,s,*counts,rows,cmd])
  print(f'| {name} | {start.split()[3]} | {status} | {duration} | {counts[0]}/{counts[1]}/{counts[2]} | {rows or "–"} |')
 print('Probe CPU',total)
