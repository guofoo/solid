from hand import *
from pathlib import Path as P
exec(P('../short7/table.py').read_text().split('def table(')[0])
def key(x):return tuple(x[k]for k in ['group','deg','r','shape','size','span','type','f','route'])
final={key(x):x for x in read('final/results.tsv')} if P('final/results.tsv').exists()else {}
rows=[];fail=[];delta=0.;mismatch=[]
for x in read('mix/results.tsv'):
 h=truth(x,24);q=truth(x,12);d=max(abs(a-b) for a,b in zip(h,q));delta=max(d,delta)
 x.update(original_volume=x['volume'],original_area=x['area'],quad_delta=d,**dict(zip('volume area x y z'.split(),h)))
 if final:
  a=final[key(x)]
  if x['state']!=a['state']or x['why']!=a['why']or x['form']=='0' and any(a[k]!=x[k] for k in ['v','ve','a','ae','cx','cy','cz','ce','raw','avol']):mismatch.append(key(x))
 if x['state']=='failed':fail.append(x);continue
 y=calc(x)
 if x.get('axes'):
  span=ast.literal_eval(x['axes']);y['axes']=span
  y['missing']=''.join(k for k,t in zip('xyz',span)if step(float(x['ce']))>=t)
  if y['vshown'][0]<.0005:y['missing']+='v'
  if y['ashown'][0]<.0005:y['missing']+='a'
 rows.append(y)
print('rows',len(rows),'failed',len(fail),Counter(x['why']for x in fail).most_common(4),'quad',delta,'mismatches',len(mismatch))
print('zero spread',Counter(x['type']for x in rows if x['form']=='0'and float(x['fv'])==0))
for form in '01234':
 for kind in ['fillet','chamfer']:
  m=[x for x in rows if x['form']==form and x['type']==kind and x['route']=='new']
  print(form,kind,len(m),*[tuple(sum(x[q+u+'_out']for x in m) for u in ['estimate','half','step'])for q in 'vac'], 'missing',Counter(x.get('missing')for x in m))
  if form in ('0','2'):
   bad=[x for x in m if any(x[q+'estimate_out']or x[q+'step_out']for q in 'vac')]
   print('bad',len(bad),Counter(x['same']for x in bad))
write('../round3_finish.tsv',rows)
if fail:write('../round3_refusals.tsv',fail)
bad=[x for x in rows if x['form']=='0'and any(x[q+'estimate_out']or x[q+'step_out']for q in 'vac')]
if bad:write('../round3_misses.tsv',bad)
