from parts2 import *
a=load('flat-1-ch');t=load('Twist')
for j in range(3):
 a['items'][j]['sketch']=t['items'][0]['sketch'];a['items'][j]['position']=[0.,0.,10.*j]
a['items'][-1]=t['items'][-1];a['items'][-1]['id']=5;a['items'][-1]['chamfer']['source']=4
save('Oblique',a)
for name,x in [('Slit',.0004),('Hair',1.e-7),('Pin',.001),('Pin2',.0011)]:
 a=load('box-1-stock');b=a['items'][0];b['shape'].update(width=10.,height=10.,depth=10.)
 c=copy.deepcopy(b);c['shape'].update(height=20.,depth=20.);c['name']='Box 2';c['position'][0]=x;add(a,c)
 i=load('Failcut')['items'][-1];i['combine']['inputs']=[1,2];add(a,i);save(name,a)
for name in ['Little','TinyV','Half']:
 a=load(name);a['items'][0]['position']=[0.,0.,0.];save(name+'Origin',a)
