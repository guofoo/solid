from pathlib import Path
import csv,os,collections
p=Path(os.environ['P'])
def read(n):
 return {r['id']:r for r in csv.DictReader((p/('h-'+n+'.tsv')).open(),delimiter='\t')}
a=read('baseline')
b=read('head')
a.update(read('oldextra'))
a['many/0.05/Top/1/0/0']=read('bsample')['many/0.05/Top']
for k in a:
 if k.startswith('many/'): a[k]['id']=k
 if k.startswith('shallow'):a[k]['tool']='sampled'
for rows in [a,b]:
 for k,r in rows.items():
    if 'fills the body' in r['error']:r['handV']=r['handA']='-';r['tool']='span'
far=['two/0.5/Top/1000000','two/0.5/Top/100000000']
def write(name,rows):
 with (p/('h-'+name+'.tsv')).open('w') as f:
    w=csv.DictWriter(f,delimiter='\t',fieldnames=next(iter(b.values())).keys(),lineterminator='\n')
    w.writeheader()
    for row in rows:w.writerow(row)
for name,rows in [('before',a),('after',b)]:
 write(name,[r for k,r in rows.items() if k not in far])
 for sel in [lambda k:k not in far,lambda k:k in a and k not in far]:
    sub=[r for k,r in rows.items() if sel(k)]
    print(name,len(sub),collections.Counter((r['route'],r['within'],r['raw']) for r in sub),sum(float(r['cpu']) for r in sub),max(float(r['cpu']) for r in sub))
 print('by tool',collections.Counter((r['tool'],r['route']) for k,r in rows.items() if k not in far))
write('far',[r[k] for r in [a,b] for k in far])
write('six',[r for rows in [a,b] for k,r in rows.items() if k.startswith(('two/','three/')) and k not in far])
write('before-misses',[r for k,r in a.items() if k not in far and r['within']=='false'])
print('moves',collections.Counter((a[k]['within'],b[k]['within']) for k in a if k not in far))
print('above',[(k,r['cpu']) for k,r in a.items() if float(r['cpu'])>60])
(p/'h-unmeasured.tsv').write_text('id\tbase\n'+''.join(k+'\t'+('CPU limit' if k=='many/0.5/Top/1/0/0' else 'not run')+'\n' for k in b if k not in a))
with (p/'h-moves.tsv').open('w') as f:
 print('id','base','head','base written','head written','base raw','head raw',sep='\t',file=f)
 for k,r in b.items():
    l=a.get(k,{})
    print(k,l.get('route','-'),r['route'],l.get('within','-'),r['within'],l.get('raw','-'),r['raw'],sep='\t',file=f)
