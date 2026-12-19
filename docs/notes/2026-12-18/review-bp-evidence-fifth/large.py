from roads import *
d=data(E/'rename/saved.solid')
d['items'][0].update(id=6,name='Points')
d['items'][2]['hole']['sketch']=6
d['next_id']=7
s={'plane':'xy','points':[],'curves':[],'constraints':[],'outlines':[],'next_ids':[65,65,65]}
for i in range(1,65):
 s['points'].append(dict(id=i,at=[5*i,0]))
 s['curves'].append(dict(id=i,number=i,type='circle',center=i,radius=1))
 s['constraints'].append(dict(id=i,number=i,type='diameter',curve=i,value=2))
 s['outlines'].append(dict(id=i,curves=[i]))
d['items'].insert(0,dict(id=1,name='Sketch 1',position=[0,0,0],rotation=[0,0,0],color=[138,160,186],visible=True,sketch=s))
print(make('large',d).stat().st_size)
