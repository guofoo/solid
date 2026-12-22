from pathlib import Path
import os,csv,ast
d=Path(os.environ['D'])
cases=[]
for line in (d/'refinedPosts.log').read_text().splitlines():
 if line.startswith('BEGIN '):
  key=line.split()[1:]
  bounds={}
 if line.startswith('LIMIT '):
  _,w,left,angle,extra=line.split()
  bounds[int(w)//2]=(left,float(left)+float(extra),float(angle)<=float(left)+float(extra))
 if line.startswith('ROW'):
  cases.append((key,bounds))
with (d/'nets.tsv').open() as f:
  r=list(csv.reader(f,delimiter='\t'))
with (d/'angles.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n')
 w.writerow(r[0]+['remaining','chargedLimit','provedWithinRemaining'])
 for row in r[1:]:
  b=next(b for k,b in cases if k==row[:3])
  w.writerow(row+list(b.get(int(row[3]),['-','-','not reached'])))
with (d/'walls.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n')
 w.writerow(['x','y','route','minExactWall','maxExactWall','roofThickness','rimThickness'])
 for line in (d/'enginePosts2.log').read_text().splitlines():
  if line.startswith('WALL'):
   _,x,y,a,b,_=line.split('\t')
   w.writerow([x,y,'exact',a,b,'-','-'])
  if line.startswith('TRIWALL'):
   _,x,y,a,b=line.split('\t')
   w.writerow([x,y,'AtSize','-','-',20-float(a),12-float(b)])
