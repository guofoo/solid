import csv,os,math,collections
from pathlib import Path
p=Path(os.environ['S'])
fig=set()
for table in ['both','sweep']:
 r=list(csv.DictReader(open(p/(table+'-after.tsv')),delimiter='\t'))
 if table=='sweep': assert len(r)==892
 for build in (['batch9'] if table=='both' else ['main9'])+['head9','after']:
  a=collections.defaultdict(collections.Counter)
  for q in r:
   v=q[build+'_grade']
   if build=='main9' and q['state']=='undo' and v=='silent':
    assert q['reader']=='offset'
    v='legacy axes'
   a[q['pick'] if table=='both' else q['reader']][v]+=1
   if build=='after':
    if q['head9_grade']=='right':assert v=='right'
    if table=='sweep' and v=='failed' and q['main9_sentence']!=q['after_sentence']:
     print('different sentence',q['repeat'],q['reader'],q['state'],q['after_sentence'])
    if q['head9_volume']!=q['after_volume']:
     fig.update(q[x+'_volume'] for x in ('head9','after'))
  print(table,build,{k:dict(v) for k,v in a.items()})
print(len(fig),sorted(fig))
(p/'figures').write_text('\n'.join(sorted(fig))+'\n')
