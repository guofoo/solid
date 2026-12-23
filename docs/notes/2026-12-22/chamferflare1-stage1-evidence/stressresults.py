from analyze import *
rows=[]
b=read('stressbase');w=read('stresswide')
for r in csv.DictReader(open(p/'stressTruth.tsv'),delimiter='\t'):
 id=r['id'];before=b[id];after=w[id]
 d=dict(r)
 d['change']=before['route']!=after['route']
 for label,rec in [('base',before),('wide',after)]:
  d.update({label+k:v for k,v in rec.items() if k!='id'})
  for q in ['V','A']:
   delta=float(rec[q.lower()])-float(r[q]) if rec['route']!='refused' else None
   d[label+'offset'+q]=delta
   d[label+'fits'+q]=abs(delta)<=float(rec['d'+q.lower()])+32*math.ulp(float(r[q])) if delta is not None else None
 rows.append(d)
write('stress',rows)
print(len(rows),collections.Counter((r['baseroute'],r['wideroute']) for r in rows))
for r in rows:
 if r['change'] and not (r['widefitsV'] and r['widefitsA']):print(r['id'],r['V'],r['widev'],r['widedv'],r['A'],r['widea'],r['wideda'])
