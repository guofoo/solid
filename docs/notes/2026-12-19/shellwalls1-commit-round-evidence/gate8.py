exec(open('gate7.py').read().split('for n in')[0])
for trial in ('a2','both'):
 a=rows(trial)
 assert base.keys()==a.keys()
 for k,b in base.items():
  x=a[k]
  if ok(b):assert ok(x),k
  if k[1]=='new' and ok(b) and b['rightStep']=='True':
   assert x['state']==b['state'] and x['rightStep']=='True',k
   for q in 'VA':
    step=float(b['step'+q])
    assert float(x['step'+q])<=step and abs(float(x[q])-float(b[q]))<=step+1e-8,k
  if k[0]=='track':assert all(x[q]==b[q] for q in ('state','V','A','stepV','stepA','centre','size')),k
 print(trial,len(a),'passed')
