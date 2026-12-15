from event import *
for k in ['mixed','full']:
 d=json.loads((parts/'event.solid').read_text());s=d['items'][2]['sketch']
 if k=='full':
  s['constraints'] += [dict(id=5,type='fix',point=1),dict(id=6,type='length',curve=1,number=1,value=60.),dict(id=7,type='length',curve=2,number=2,value=10.)];s['next_ids'][2]=8
 else:
  s['points'] += [dict(id=5,at=[-21.,1.]),dict(id=6,at=[-10.,2.])]
  s['curves'].append(dict(id=5,type='line',number=5,a=5,b=6,drawing=True));s['next_ids'][:2]=[7,6]
 save(d,'event'+k)
 source=(report/'eventcheck.py').read_text().replace("'event'+str(wd)","'event'+k+str(wd)").replace("'event.solid'","('event'+k+'.solid')")
 exec(source)
