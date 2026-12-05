from parts import *
from copy import deepcopy
T=json.loads((out/'truth.json').read_text())
bx=box(1,100,100,100.000000055)
save('decision-stock',[bx],1000000.00055,'100×100×100.000000055')
for d in [.009,.01,.012,.015,.018,.023]:
 tool=box(2,10,10,10,pos=(55-d,55-d,50.0000000275+3))
 save('decision-'+str(d),[bx,tool,comb(3,1,2)],1000000.00055-d*d*2,'box with corner notch of width '+str(d)+' squared times 2')
for name,src in [('cross','replay-cross'),('fillet','round-rim-fillet'),('pole','ball-trim-pole')]:
 base=json.loads((parts/(src+'.solid')).read_text())['items']
 i=base[-1]['id'];v=T[src]['vol']
 save('mirror-'+name,base+[feature(i+1,'mirror',i,plane='yz',offset=40,keep=True)],2*v,'seed and its separated mirror, volume doubled')
 save('pattern-'+name,base+[feature(i+1,'pattern',i,type='linear',axis='x',whole_body=True,spacing=60,count=3)],3*v,'three separated copies of the seed')
for name,row in rows.items():T[name]=row
(out/'truth.json').write_text(json.dumps(T,indent=2))
