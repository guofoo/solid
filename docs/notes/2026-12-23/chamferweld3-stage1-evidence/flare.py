import csv,collections,sys
from pathlib import Path
D=Path(__file__).parent
source=Path("docs/notes/2026-12-23/chamferflare2-evidence/last.tsv")
hand=list(csv.DictReader(source.open(),delimiter='\t'))
def data(tag):
 return {row[1]:row[2:] for row in csv.reader((D/(tag+'flare.out')).open(),delimiter='\t') if row[0:1]==['DATA']}
a=data('retry');b=data('R')
assert len(a)==len(b)==len(hand)==630
with (D/'flare.tsv').open('w') as out:
 print('case','handV','handA','base','trial','newV','newdV','newA','newdA','same_fields','missV','missA',sep='\t',file=out)
 for group in (hand[:522],hand[522:]):
  c=collections.Counter()
  for h in group:
   name=h['id'];before=a[name];trial=b[name]
   fields=trial[1],trial[2],trial[5],trial[6]
   route=trial[0]
   c[before[0],route]+=1
   if before!=trial:c['different']+=1
   mv=ma='-'
   if route!='refused':
    v,dv,area,da=map(float,fields)
    mv=abs(v-float(h['V']))>dv
    ma=abs(area-float(h['A']))>da
    if mv:c[route,'missV']+=1
    if ma:c[route,'missA']+=1
   print(name,h['V'],h['A'],before[0],route,*fields,before==trial,mv,ma,sep='\t',file=out)
  print(len(group),c)
