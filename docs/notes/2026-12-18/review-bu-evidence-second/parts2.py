from pathlib import Path
import os,json,copy,math,shutil
p=Path(os.environ['SECOND'])/'parts'
def load(n):return json.load(open(p/(n+'.solid')))
def save(n,a): (p/(n+'.solid')).write_text(json.dumps(a))
def add(a,b):
 i=a['next_id'];b['id']=i;a['items'].append(b);a['next_id']=i+1;return b
for name,x,y,z in [('Nano',1e-7,100,100),('Narrow',.0004,10,10),('Half',.0005,10,10),('TinyV',.05,.05,.1),('Just',.1,.1,.05),('SmallMass',.5,.5,.5),('Equals',.001,100,100),('Less',.0004999,100,100),('Little',.0004,.0004,.0004)]:
 a=load('box-1-stock');b=a['items'][0];b['shape'].update(width=x,height=y,depth=z);b['position']=[1000.,-10.,-30.];save(name,a)
for name,r,angle,x in [('Twist',3,-45,0),('Untwist',3,0,0),('TwistFar',3,-45,1000),('TwistNegative',3,-45,-12)]:
 a=load('Huge1');i=a['items'][-1];i['chamfer']['size']=r;i['rotation']=[0.,0.,angle];i['position']=[x,0.,0.];save(name,a)
a=load('flat-0.05-big');a['items'][-1]['position']=[1000.,0.,0.];save('FarSmall',a)
shutil.copyfile('samples/plate.solid',p/'Plate.solid')
for t in ['ch','fil','cut']:
 a=load('flat-1-'+t);i=a['items'][-1]
 if t=='ch':i['chamfer']['size']=100.
 elif t=='fil':i['fillet']['radius']=100.
 else:a['items'][-2]['shape'].update(width=80.,height=80.,depth=80.)
 save('Fail'+t,a)
 if t!='ch':continue
 two=copy.deepcopy(a);b=load('box-1-stock')['items'][0];b['name']='Other block';b['position']=[45.,12.,0.];b['shape']['height']=10.;add(two,b)
 save('Both',two)
 two['items'][-2]['visible']=False;save('Hidden',two)
 two['items'][-2]['visible']=True;two['items'][3]['name']='Bracket stock with the unusually long label 123456789';save('Long',two)
 nested=copy.deepcopy(a);b=load('flat-1-filhole')['items'][-1];b['hole']['source']=5;add(nested,b);save('Nested',nested)
 double=copy.deepcopy(a);b=load('flat-1-fil')['items'][-1];b['fillet']['source']=5;b['fillet']['radius']=90.;add(double,b);save('DoubleBad',double)
for name in ['Failch','Failfil','Failcut','Both','Hidden','Nested','DoubleBad','Twist','TinyV','Nano','Plate']:
 a=load(name);print(name,a['items'][-1]['name'],a['items'][-1].get('id'))
