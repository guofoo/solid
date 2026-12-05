from pathlib import Path
from math import *
import json,copy
o=Path(__file__).resolve().parents[1];d=o/'side';d.mkdir(exist_ok=True);old=o.parent
def get(n):return json.loads((old/'parts'/(n+'.solid')).read_text())
refs={}
def save(n,a,v,method,extras={}):
 (d/(n+'.solid')).write_text(json.dumps(a,indent=2));refs[n]=dict(v=v,method=method,**extras)
def integrate(f,lo,hi,n=32768):return (hi-lo)/(3*n)*(f(lo)+f(hi)+sum((2 if i%2==0 else 4)*f(lo+(hi-lo)*i/n) for i in range(1,n)))
for dx in [.00008,.00010,.00012,.00015,.000175,.00019,.000199,.000201]:
 a=get('same-pattern-1e-5');a['items'][-1]['pattern']['spacing']=dx
 v=180000-200*(pi*25+50*asin(dx/10)+dx*sqrt(25-dx*dx/4))
 save('spacing-'+str(dx),a,v,'union of two diameter-10 drill disks times 200')
def mk(n):
 a=get('replay-fillet');ext=a['items'][1];a['items']=a['items'][:1]
 h=get('same-pattern-1e-5')['items'][1];h['hole']['diameter']=4.6;h['hole']['at']['point']=[0,10,0];a['items'].append(h)
 ext['id']=3;ext['name']='Feature 3';ext.pop('fillet',None);ext[n]=dict(source=2,edges=[[0,10,15]]);ext[n]['radius' if n=='fillet' else 'size']=2.3;a['items'].append(ext)
 loss=2.3**2*(1-pi/4 if n=='fillet' else .5)
 save(n+'-after-drill',a,24000-20*pi*2.3**2-40*loss,'40×20×30 less through disk and extruded corner',{'faceplate':40*30-pi*2.3**2})
for n in ['fillet','chamfer']:mk(n)
a=get('shelled-fillet');a['items'].pop(1);s=a['items'][-1]['shell'];s.update(source=1,thickness=1.3);save('shell-1.3',a,26*22*18-23.4*19.4*15.4,'outer minus inward-offset box')
a=get('torus-plane-x3');a['items'][2]['position'][0]=29.25
def inttor(f,lo=-pi/2,hi=pi/2):return integrate(lambda t:18*cos(t)**2*(12+3*sin(t))*f(12+3*sin(t)),lo,hi)
save('torus-cut-x4.25',a,inttor(lambda r:2*pi-2*acos(4.25/r)),'radial shells: retained angular span 2π−2acos(4.25/ρ)')
a=get('torus-arcs-bore');a['items'][2]['shape']['radius']=13.2;save('torus-cut-r13.2',a,inttor(lambda r:2*pi,asin(.4),pi/2),'radial shells ρ=12+3sin(t), ρ≥13.2')
for kind in ['mirror','pattern']:
 a=get(kind+'-cross');a['items'][1]['shape']['radius']=2.7
 if kind=='pattern':a['items'][-1]['pattern'].update(axis='z',spacing=39,count=4)
 else:a['items'][-1]['mirror']['offset']=37
 common=8*2.7**2*integrate(lambda t:cos(t)**2*sqrt(100-2.7**2*sin(t)**2),0,pi/2)
 save(kind+'-cross-2.7',a,(2 if kind=='mirror' else 4)*(4000*pi-common),'nonoverlapping copies times stock minus perpendicular cylinder intersection')
for axis in [1,2]:
 a=get('replay-cross');a['items'][-1]['position'][axis]=1e6;a['items'][-1]['rotation']=[17,31,-23]
 save('far-'+'xyz'[axis]+'-turned',a,4000*pi-8*4*integrate(lambda t:cos(t)**2*sqrt(100-4*sin(t)**2),0,pi/2),'rigid transformation preserves volume')
for n,dim in [('tiny-prism',[.01,.012,.014]),('metre-plate',[10000,3,280])]:
 a=get('two-roots');a['items']=a['items'][:1];a['items'][0]['shape'].update(zip(['width','height','depth'],dim))
 vol=prod(dim);area=2*(dim[0]*dim[1]+dim[0]*dim[2]+dim[1]*dim[2])
 if n=='metre-plate':
  h=get('same-pattern-1e-5')['items'][1];h['hole'].update(diameter=.8);h['hole']['at']['point']=[0,1.5,0];a['items'].append(h);vol-=3*pi*.4**2;area+=2*pi*.4*(3-.4)
 save(n,a,vol,'rectangular prism, subtract cylindrical hole where present',{'area':area})
a=get('two-roots');a['items'][0]['shape']['width']=11;a['items'][1]['shape']['radius']=3.4
save('two-new-roots',a,None,'11×12×11 and π·3.4²·10',{'roots':{'1':1452,'2':pi*3.4**2*10}})
(o/'side-truth.json').write_text(json.dumps(refs,indent=2))
(o/'side.list').write_text(''.join('S/'+p.stem+'\t'+str(p)+'\t-\t'+str(refs[p.stem]['v'])+'\n' for p in sorted(d.glob('*.solid'))))
