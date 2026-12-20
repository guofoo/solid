import csv,collections
from pathlib import Path
for table,keys,ok,vol,place,err in [('nested_merged',4,5,6,7,8),('made_after',6,7,13,8,14)]:
 def read(p):
  data=list(csv.reader(open(Path(p)/('stage2_toggle_'+table+'.tsv')),delimiter='\t'))[1:]
  d={tuple(r[:keys]):r for r in data}
  assert len(data)==len(d)
  return d
 a,b,c=map(read,['results-bad73086','results-8ad485e5','/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/repeattoggle1-stage2-evidence'])
 print(table,len(a),len(b),len(c),len(a.keys()^b.keys()),len(b.keys()^c.keys()))
 if a.keys()!=b.keys():print(a.keys()-b.keys())
 for d in [a,b,c]:print(collections.Counter(r[ok] for r in d.values()))
 for t,f in [('vs report',lambda i:b[i]!=c[i]),('loss',lambda i:a[i][ok]=='true' and b[i][ok]!='true'),('delta',lambda i:a[i][ok]==b[i][ok]=='true' and (a[i][vol]!=b[i][vol] or a[i][place]!=b[i][place])),('fail msg',lambda i:b[i][ok]=='false' and b[i][err]!=a[i][err])]:
  rows=[i for i in b if f(i)]
  print(t,len(rows),rows[:3])
 if table=='nested_merged':
  for d in [a,b]:
   print(collections.Counter(r[err].split(':')[0].split(' cannot')[0][:44] for i,r in d.items() if b[i][ok]=='false'))
  for i in b:
   if b[i][ok]=='false' and b[i][err]!=a[i][err]:print(i,'main',a[i][err][:170],'trial',b[i][err][:170])
 else:
  for d in [a,b]:
   print(collections.Counter(r[place] for i,r in d.items() if r[ok]=='true'))
  for i,r in b.items():
   if r[ok]=='true' and r[place] not in ('plate','original','copy','orig'):print(i,r[place],a[i][place])
