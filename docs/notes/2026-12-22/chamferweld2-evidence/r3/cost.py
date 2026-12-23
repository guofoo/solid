from price import *
rows=list(csv.DictReader((s/'grid3.tsv').open(),delimiter='\t'))
q=[]
with (s/'cost3.tsv').open('w') as f:
 print('case','route',*[p+'_'+u for p in 'VAC' for u in ['miss','baseline','additional','total','additional_over_miss','total_over_miss','step_before','step_after']],sep='\t',file=f)
 for r in rows:
  if r['route']=='failed':continue
  parts=[]
  for p in 'VAC':
   miss,baseline,add,total=[float(r[p+'_'+col]) for col in ('miss','without_weld','rise_from_weld','doubt')]
   assert total>=miss and add>=0
   parts.extend([miss,baseline,add,total,ratio(add,miss) if miss else '-',ratio(total,miss) if miss else '-',r[p+'_step_before'],r[p+'_step']])
  q.append([r['case'],r['route'],*parts])
 for x in sorted(q,key=lambda row:(-(row[6] if isinstance(row[6],float) else 0),row[0])):print(*x,file=f,sep='\t')
for tag,filt in [('all',lambda x:True),('direct',lambda x:len(x[0].split())<5 or x[0].endswith(' new')),('added',lambda x:len(x[0].split())<5),('new_under',lambda x:len(x[0].split())<5 and x[2]>x[3])]:
 by=[(x[6],x[0]) for x in q if x[1]=='exact' and not x[0].endswith('open') and x[2] and x[4] and filt(x)]
 print(tag,len(by),max(by),'over10',sum(v>10 for v,k in by))
 print(collections.Counter(k.split()[0] if len(k.split())<5 else k.split()[-1] for v,k in by if v>10))
