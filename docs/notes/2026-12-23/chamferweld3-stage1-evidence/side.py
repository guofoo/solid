import csv,collections
from pathlib import Path
p=Path(__file__).parent
def readings(name):
 return {tuple(r[1:3]+r[4:5]):r[3:12] for r in csv.reader((p/name).open(),delimiter='\t') if r[0:1]==['READING']}
a=readings('retrybore.out');b=readings('Rbore.out')
assert len(a)==len(b)==70
with (p/'bore.tsv').open('w') as f:
 print('gap','pass','field',*[x+'_'+k for x in ('head','R') for k in ('route','field','raw','hand','doubt','rounded','step','holds','written_ok')],sep='\t',file=f)
 for key in a:
  print(*key,*a[key],*b[key],sep='\t',file=f)
  if key[2]=='V':print(*key,*b[key])
def table(name):
 return {r['id']:r for r in csv.DictReader((p/name).open(),delimiter='\t')}
a=table('basetrap-traps.tsv');b=table('Rtrap-traps.tsv')
assert len(a)==len(b)==48
c=collections.Counter()
with (p/'traps.tsv').open('w') as f:
 print('stock','head','trial','V','Vhand','dV','A','Ahand','dA','Cmiss','dC','Vok','Aok','Cok',sep='\t',file=f)
 for name,r in b.items():
  c[a[name]['route'],r['route'],r['vok'],r['aok'],r['ok']]+=1
  print(name,a[name]['route'],r['route'],*[r[k] or '-' for k in ('v','vhand','dv','a','ahand','da','miss','doubt','vok','aok','ok')],sep='\t',file=f)
print(c)
