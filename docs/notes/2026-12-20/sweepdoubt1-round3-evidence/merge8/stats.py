from table import *
orig={(x['path'],x['r'],x['p'],x['size']):x for x in read('head/short.tsv') if x['group']=='single'and x['route']=='new'}
summary=[]
m=list(read('../round3_finish.tsv'))
for i in '01234':
 for route in ('new','command','mesh'):
  for op in ('fillet','chamfer','both'):
   z=[x for x in m if x['form']==i and x['route']==route and(op=='both'or x['type']==op)]
   def outside(x,t):return any(x[q+t+'_out']=='1'for q in 'vac')
   a=dict(form=i,route=route,op=op,cells=len(z),same=sum(x['same']=='true'for x in z),any_miss=sum(outside(x,'estimate')or outside(x,'step')for x in z),any_step=sum(outside(x,'step')for x in z),unreadable=sum(bool(x['missing'])for x in z),all_ok=sum(not (outside(x,'estimate')or outside(x,'step')or x['missing'])for x in z))
   for q in 'vac':
    for t in ['estimate','half','step']:a[q+t]=sum(int(x[q+t+'_out'])for x in z)
   if route=='new'and(op=='both'or i=='0'):print(*a.values())
   summary.append(a)
write('../round3_finish_summary.tsv',summary)
bad=[]
for x in read('../round3_misses.tsv'):
 a=orig[x['deg'],x['r'],x['shape'],x['size']]
 v=float(a['raw'])-float(x['raw']);w=float(x['original_volume'])-float(x['volume'])
 if x['same']=='false'and x['route']=='new':print(x['shape'],x['deg'],x['r'],x['size'],v,w,v/w)
 bad.append(dict(**x,stock_raw=a['raw'],removed_raw=v,removed_hand=w,fraction=v/w))
write('../round3_loss.tsv',bad)
