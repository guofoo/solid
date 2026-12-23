from read import *
head=read('final-mechanism')
baseline=read('mechanism')
assert set(head)==set(baseline)
def step(x):
 return max(.001,10**math.ceil(math.log10(2*float(x))))
summary=Counter()
with (w/'mechanism-cost.tsv').open('w') as f:
 print('plane upright skin rotation_axis degrees translation_axis distance construction property then now'.replace(' ','\t'),file=f)
 for k,v in head.items():
  b=baseline[k]
  if b[0]!=v[0]:summary['route']+=1
  for ix,p in [(3,'v'),(6,'a'),(9,'c')]:
   if b[ix-1]!=v[ix-1]: summary['raw',p]+=1
   if step(v[ix])>step(b[ix]):
    print(*k,p,step(b[ix]),step(v[ix]),sep='\t',file=f)
    summary[p,'coarser']+=1
   if step(v[ix])<step(b[ix]):summary[p,'finer']+=1
print(summary)
