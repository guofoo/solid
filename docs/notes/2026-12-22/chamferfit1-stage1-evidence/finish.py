from pathlib import Path
import os,csv,collections
s=Path(os.environ['S'])
def read(n):return list(csv.DictReader(open(s/(n+'.tsv')),delimiter='\t'))
def write(n,rows):
 with open(s/(n+'.tsv'),'w') as f:csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
runs=(s/'runs.tsv').read_text().splitlines()
commands=(s/'commands').read_text().splitlines()
assert len(runs)==len(commands)==108
report=[['date_start','name','exit','seconds','passed/failed/ignored_or_rows','command']]
for row,line in zip(runs,commands):
 row=row.split('\t')
 assert line.split()[3]==row[1] and (s/(row[1]+'.out')).exists()
 report.append([*row,line.split(' ',4)[4]])
write('runs',report)
out=[['sample','tree','rows','exact','L2','L3','L4','failed','held','missed','route_changes','written_changes','doubt_changes']]
for g,n in [('primary',318),('band',621),('width',253),('parts',237)]:
 rows=read(g)
 assert len(rows)==4*n
 base={r['case']:r for r in rows if r['tree']=='base'}
 assert len(base)==n
 for t in ('base','Kfinal','Ffinal','Dfinal'):
  data=[r for r in rows if r['tree']==t]
  assert len(data)==n and {r['case'] for r in data}==set(base)
  if g=='parts':
   assert len({r['case'].rsplit(' #',1)[0] for r in data})==235
   assert all(all(base[r['case']][key]==r[key] for key in ['route','raw','value','doubt','written','sentence']) for r in data)
  for k in sorted({r['kind'] for r in data}):
   a=[r for r in data if r['kind']==k]
   out.append([g+'-'+k,t,len(a),*[sum(r['route']==x for r in a) for x in ['exact','L2','L3','L4','failed']],*[sum(r['covered']==x for r in a) for x in ['yes','no']],*[sum(r[x]!=base[r['case']][x] for r in a) for x in ['route','written','doubt']]])
write('summary',out)
assert len(read('routes'))==870
print('All keys, corpus, commands, comparisons held.')
for r in out[1:9]:print(*r)
