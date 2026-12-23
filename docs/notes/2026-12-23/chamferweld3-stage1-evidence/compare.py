from pathlib import Path
import csv,math,collections,sys
D=Path(__file__).parent
def load(file,keys):
 with (D/file).open() as f:return {tuple(row[k] for k in keys):row for row in csv.DictReader(f,delimiter='\t')}
tags=['']+sys.argv[1:]
def fname(tag,side):
 if side:return (tag+'side' if tag else 'base')+'-item4-side.tsv'
 return (tag or "full")+"law-law.tsv"
for side in [False,True]:
 keys=['case','pass'] if side else ['id']
 allrows=[load(fname(t,side),keys) for t in tags]
 rows=allrows[0]
 for r in allrows:assert r.keys()==rows.keys()
 fields=['route','c_miss','c_err','c_ok','v_ok','a_ok'] if side else ['route','miss','doubt','ok','step','shown','vok','aok']
 groups=['review'] if side else ['sweep','side']
 for group in groups:
  out=(D/(group+'.tsv')).open('w')
  print(*keys,*([] if side else ['pred','hand']),*[f'{t or "head"}_{field}' for t in tags for field in fields],sep='\t',file=out)
  counts=collections.Counter()
  for key,row in rows.items():
   if side and row['c_ok']!='false':continue
   if not side and (key[0].startswith('R')!=(group=='sweep')):continue
   data=[]
   for t,r in zip(tags,allrows):
    q=r[key];data.extend(q[k] or '-' for k in fields)
    counts[t,q['route']]+=1
    for k in fields:
     if q[k]=='false':counts[t,k]+=1
   print(*key,*([] if side else [row['pred'] if row['route']!='refused' else '-',row['hand'] or '-']),*data,sep='\t',file=out)
  print(group,counts)
  out.close()
 if not side and 'B' in tags:
  b=allrows[tags.index('B')];lost=collections.Counter()
  with (D/'price.tsv').open('w') as out:
   print('case','head_ok','head_shown','B_shown','head_step','B_step','lost',sep='\t',file=out)
   for key,x in rows.items():
    if not key[0].startswith('R'):continue
    y=b[key];n=round(math.log10(float(y['step'])/float(x['step'])))
    lost[x['ok'],n]+=1
    print(*key,x['ok'],x['shown'],y['shown'],x['step'],y['step'],n,sep='\t',file=out)
  print('loss',lost)
 if side:
  for t,r in zip(tags,allrows):
   print('review-all',t,collections.Counter((q['route'],q['c_ok'],q['v_ok'],q['a_ok']) for q in r.values()))
