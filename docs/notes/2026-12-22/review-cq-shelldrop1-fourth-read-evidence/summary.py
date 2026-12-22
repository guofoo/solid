from pathlib import Path
import os,math,re,csv,ast,collections
D=Path(os.environ['D']);B=D.parent/'read3'
def rows(name,tag):
 return [l.split(' ... ')[-1].split('\t')[1:] for l in (D/(name+'.log')).read_text().splitlines() if l.split(' ... ')[-1].startswith(tag+'\t')]
def save(name,headers,rows):
 with (D/(name+'.tsv')).open('w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(headers.split());w.writerows(rows)
def times():
 l=[]
 for row in (D/'times').read_text().splitlines():
  n,s,rc,dt=row.split('\t')
  r=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',(D/(n+'.log')).read_text())
  l.append([n,s,rc,*[sum(int(x[i]) for x in r) for i in range(3)],dt])
 save('runs','name start exit passed failed ignored sec',l)
def compare(n,tag,err):
 tables=[]
 for side in ['before','after']:
  d={r[0]:r[1:] for r in rows(n+'_'+side,tag)}
  for k,e in rows(n+'_'+side,err):d[k]=['refused',e]
  print(n,side,collections.Counter(r[0] for r in d.values()));tables.append(d)
 a,b=tables
 print('unmatched',set(a)^set(b))
 report=[]
 for k in a:
  if k not in b:continue
  r,t=a[k],b[k]
  if r!=t:print(k,r[0],t[0],r[-1],t[-1])
  report.append([k,r[0],t[0],r[1],t[1],r[2] if len(r)>2 else '-',t[2] if len(t)>2 else '-',r[-1],t[-1],r==t])
 save(n,'key before after V0 V1 A0 A1 last0 last1 identical',report)
def sweep(n):
 rows0=rows(n,'SW')
 out=[]
 for r in rows0:
  diff=float(r[3])-3314.982917698135
  out.append([*r,diff,abs(diff)>float(r[5])])
 save(n,'axis p exact V A doubtV doubtA stepV shownV areas reason delta exceeds',out)
 for j in range(3):
  print(n,j,[(r[1],r[2][0],int(r[-1])) for r in out if int(r[0])==j])
if __name__=='__main__':
 times();compare('repeat','BUILT','ERR');compare('routes','ROW','REJECT')
