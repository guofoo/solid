from read import *
data={}
for line in (w/'prices.out').read_text().splitlines():
 if 'PRICES\t' in line:
  v=line.split('PRICES\t',1)[1].split('\t')
  data[v[0]]=v[1:]
def step(e):
 return max(0.001,10.**math.ceil(math.log10(float(e)*2))) if float(e)>0 else 0.001
summary=Counter()
with (w.parent/'grid3.tsv').open() as f,(w/'prices.tsv').open('w') as o,(w/'coarser.tsv').open('w') as c:
 for fil in [o,c]:
  print('set case route property old_raw new_raw old_doubt new_doubt old_step new_step change'.replace(' ','\t'),file=fil)
 for row in csv.DictReader(f,delimiter='\t'):
  k=row['case']
  a=data.pop(k)
  route={'true':'exact','false':'about','failed':'failed'}[a[0]]
  assert row['route']==route,(k,row['route'],route)
  group='rail' if row['set']!='old' else k.split()[-1]
  summary['rows',group,route]+=1
  if route=='failed':
   print(group,k,route,sep='\t',file=o)
   continue
  for i,p in enumerate('VAC'):
   old,oe=row[p+'_shown_input'],row[p+'_doubt']
   new,ne=a[i*2+1:i*2+3]
   if ast.literal_eval(old)!=ast.literal_eval(new):
    summary['raw',p]+=1
   os_,ns=step(oe),step(ne)
   change='coarser' if ns>os_ else 'finer' if ns<os_ else 'same'
   summary['step',p,change]+=1
   for fil in ([o,c] if change=='coarser' else [o]):
    print(group,k,route,p,old,new,oe,ne,os_,ns,change,file=fil,sep='\t')
print('extra',len(data),'summary',summary)
