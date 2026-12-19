from pathlib import Path
from collections import Counter,defaultdict
import json,math
p=Path(__file__).parent
entries=defaultdict(dict);counts=Counter();ap=Counter();unread=[];fail=[];seen=Counter()
for name in ['corpus.tsv','add.tsv']:
 for row in open(p/name):
  x=row.strip().split('\t')
  if len(x)<2:continue
  if x[1] in ['OPEN','NO']:
   counts[x[1]]+=1
   if x[1]=='NO':unread.append(x)
   continue
  if len(x)<4:continue
  entries[x[0]][int(x[1])]=x
  counts[x[3]]+=1
  if x[-1]=='false':counts['fresh']+=1
  if x[3]=='ERR':fail.append(x)
  if x[3]=='AP':ap[x[15]]+=1
print(counts,'bad extensions',Counter(i[0].split('.solid')[-1] for i in unread))
print(ap)
(p/'unread.txt').write_text(''.join('\t'.join(x)+'\n' for x in unread if not x[0].endswith('.log')))
(p/'failures.txt').write_text(''.join('\t'.join(x)+'\n' for x in fail))
table=[]
for f,results in entries.items():
 if not any(len(x)>3 and x[3]=='AP' for x in results.values()):continue
 doc=json.load(open(f)); items={i['id']:i for i in doc['items']}
 for j,x in results.items():
  i=items.get(j,{})
  k=next((k for k in ['fillet','chamfer','shell','hole','pattern','mirror','combine','rib'] if k in i),None)
  if not k:continue
  op=i[k];inputs=op.get('inputs',[op.get('source')])
  ins=[results.get(y,['','','','?'])[3] for y in inputs]
  if 'AP' not in ins and x[3]!='AP':continue
  flag=('IN' if 'AP' in ins else 'OUT')+('-off' if i.get('suppressed') else '')
  kind=op.get('mode',op.get('type',k));row=[flag,f,str(j),kind,','.join(ins),x[3]]
  if x[3]=='AP':
   step=float(x[7]); v=float(x[5])
   shown=round(math.floor(v/step+.5)*step,3)
   row+=['unavailable' if shown<.0005 else str(shown),x[5],x[6],x[15]]
  elif x[3]=='ERR':row+=[x[4]]
  table.append(row)
  seen[flag,kind,x[3]]+=1
print(seen)
print('files',len(set(x[1]for x in table)),'rows',len(table))
(p/'inventory.tsv').write_text(''.join('\t'.join(x)+'\n' for x in table))
for key in sorted(set(x[0] for x in table)):
 print(key,len(set(x[1] for x in table if x[0]==key)),len([x for x in table if x[0]==key]))
