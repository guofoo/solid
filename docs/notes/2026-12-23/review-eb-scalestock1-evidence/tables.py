from check import *
cols=['F/C/E','exact','V','stepV','A','stepA','centre','stepC','deltaV','errV','rawV','rawC','reason']
for name,pre,post in [('band',['handVAxyz','bend'],[]),('mix',[],['edgeAt20','curvedComponents','normalHash']),('readers',[],[]),('tracked',['cpu_us'],['sizeStep']),('side',['normal','handV'],[]),('saved-save1',['handV','stockExact','faceNormal','edgeFound','itemsEqual','roots','coordinateHash'],[]),('saved-open1',['handV','stockExact','faceNormal','edgeFound','itemsEqual','roots','coordinateHash'],[]),('witness',[],[])]:
 with open('both-'+name+'.tsv','w') as f:
  print('tree','key',*pre,*cols,*post,sep='\t',file=f)
  for t in ['base','trial']:
   for k,r in data(t+'-'+name).items():print(t,k,*r,sep='\t',file=f)
for out in ['chains','angle','size','join','tags']:
 l=open('out-'+out+'.log').read()
 print(out,l.count('panicked at'),l[l.rfind('panicked at'):][:97])
