import csv,sys,collections
from pathlib import Path
d=Path(__file__).parent
def rows(f):
 return {r['case']:r for r in csv.DictReader((d/(f+'-item8-ordinary.tsv')).open(),delimiter='\t')}
a=rows('roots');b=rows('Oroots')
counts=collections.Counter()
assert len(a)==len(b)==50
with (d/'ordinary.tsv').open('w') as out:
 for name,r in a.items():
  t=b[name];moved=[k for k in r if r[k]!=t[k]]
  counts[tuple(moved)]+=1
  print(name,*[f'{k} {r[k]} -> {t[k]}' for k in moved] or ['same'],sep='\t',file=out)
print(counts)
