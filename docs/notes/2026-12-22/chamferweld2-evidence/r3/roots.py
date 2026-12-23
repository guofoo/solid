from price import *
def roots(tag):
 lines=(w/(tag+'-parts.out')).read_text().splitlines()
 result={r[1]:r[2:] for r in [l.split('\t') for l in lines if l.startswith('ENDROW\t')]}
 names={k.rsplit(' #',1)[0] for k in result}
 assert names==set((s/'parts').read_text().splitlines())
 print(tag,len(names),len(result),collections.Counter(x[0] for x in result.values()),lines[-3:])
 return result
a=roots('before')
b=roots('final')
assert set(a)==set(b)
with (s/'parts3.tsv').open('w') as f:
 print('part_and_root','identical','tree','route','raw','volume','doubt','readable','unmeasured','reason',sep='\t',file=f)
 for k in sorted(b):
  if a[k]!=b[k]: print('changed',k)
  for t,rows in [('c607aee4',a),('repaired',b)]:
   r=rows[k]
   print(k,a[k]==b[k],t,r[0],r[4],r[2],r[3],r[5],r[6],r[7],sep='\t',file=f)
