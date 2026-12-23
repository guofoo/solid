from read import *
def analyze(tag):
 rows=[]
 for l in (w/(tag+'.out')).read_text().splitlines():
  if 'ROW\t' not in l:continue
  v=l.split('ROW\t')[1].split('\t');k=v.pop(0)
  if len(v)==10:
   e=[float(v[i+1])-float(v[i]) for i in (1,4)]+[x-y for x,y in zip(ast.literal_eval(v[8]),ast.literal_eval(v[7]))]
   d=[float(v[j]) for j in [3,6,9,9,9]]
   v+=e+[''.join(c for c,a,b in zip('VAxyz',e,d) if abs(a)>b) or 'ok']
  else:v=[v[0]]+['-']*14+[v[1]]
  rows.append([k]+v)
 with (w/(tag+'.tsv')).open('w') as f:
  print('case route handV V dV handA A dA handC C dC errV errA errX errY errZ misses_or_reason'.replace(' ','\t'),file=f)
  for r in rows:print(*r,file=f,sep='\t')
 print(tag,len(rows),Counter((v[1],v[-1][:14]) for v in rows))
 for v in [v for v in rows if v[-1]!='ok' and v[0].endswith('built')][:10]:print(v[0],v[1],v[-1][:40],v[11:14])
for a in sys.argv[1:]:analyze(a)
