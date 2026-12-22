import csv,os
from pathlib import Path
D=Path(os.environ['D'])
def write(name,header,rows):
 with open(D/(name+'.tsv'),'w') as file:
  w=csv.writer(file,delimiter='\t',lineterminator='\n'); w.writerow(header.split());w.writerows(rows)
out=[]
for l in (D/'refinedPosts.log').read_text().splitlines():
 if l.startswith('BEGIN '):key=l.split()[1:]
 if l.startswith('DROUND '):out.append(key+l.split()[1:])
write('distance','x y c offset dRound distBound available',out)
r=[]
for name in ['redFacade','redEngine']:
 for l in (D/(name+'.log')).read_text().splitlines():
  if l.startswith('net tilt ') or l.startswith('edited ') or l.startswith('assertion '):r.append([name,l])
write('red','run panic',r)
