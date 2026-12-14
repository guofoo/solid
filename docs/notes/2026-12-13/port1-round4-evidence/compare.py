# The body table on the round-4 head against the tag's side (left columns) of review AQ's *-bodies.tsv.
from pathlib import Path
import collections,sys
T=Path('/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/third')
log=Path(sys.argv[1])
files=(T/'list').read_text().splitlines()+['made%d'%i for i in range(20)]
jobs={};result={}
for line in log.read_text().splitlines():
 if 'JOB\t' in line:
  s,i,n,j=line.split('JOB\t')[1].split('\t');jobs[s,int(i),int(n)]=int(j)
 if 'RESULT\t' in line:
  j,exact,v,area,why=line.split('RESULT\t')[1].split('\t');result[int(j)]=(exact,None if v=='-' else float(v),area,why)
print('jobs',len(jobs),'distinct',len(set(jobs.values())),'results',len(result))
assert len(result)==len(set(jobs.values()))
total=0;alldiff=[]
for mode,name in [('tag','tag'),('head','head'),('edit','edit'),('source','source')]:
 rows={}
 for line in (T/(name+'-bodies.tsv')).read_text().splitlines():
  c=line.split('\t');rows[int(c[0]),int(c[1])]=(c[2],(c[3],None if c[4]=='None' else float(c[4]),c[5],c[6]),(c[7],None if c[8]=='None' else float(c[8]),c[9],c[10]))
 mine={(i,n):result[j] for (s,i,n),j in jobs.items() if s==mode}
 if set(mine)!=set(rows):print(mode,'keys differ',len(set(mine)^set(rows)))
 kinds=collections.Counter();diff=[];six=0;vs_prior=0
 for k in sorted(set(mine)&set(rows)):
  path,tag,prior=rows[k];me=mine[k];kinds[me[0]]+=1;total+=1
  if me[0]!=tag[0] or (('failed' in (me[0],tag[0])) and me[3]!=tag[3]) or me[3]!=tag[3]:diff.append((mode,k,path,tag,me))
  if me[1] is not None and tag[1] is not None and round(me[1],6)!=round(tag[1],6):six+=1
  if me!=prior:vs_prior+=1
 print(f'{mode}: {len(rows)} results; exact {kinds["true"]}, approximate {kinds["false"]}, failed {kinds["failed"]}; state or words differing from the tag {len(diff)}; volume differing at six places {six}; any field differing from e579e635 {vs_prior}')
 alldiff+=diff
print('total',total,'differences',len(alldiff))
for d in alldiff:print('DIFF',*d,sep='\t')
