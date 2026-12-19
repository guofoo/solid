from pathlib import Path
import json,os,copy
p=Path(os.environ['REPORT'])/'parts';p.mkdir(exist_ok=True)
b=Path('docs/notes/2026-12-15/review-bq-evidence/parts')
def save(n,d):
 d['next_id']=max(x['id'] for x in d['items'])+1
 (p/(n+'.solid')).write_text(json.dumps(d))
for f in b.glob('*unchecked'):
 d=json.load(open(f));save('B'+f.name.split('top-')[1].split('.')[0],d)
 if 'together' in f.name:
  d['items']=d['items'][:6];save('Bpair',d)
for shape in 'FR':
 for k in (1,2):
  for t in ('a','e'):
   for case in ['stock','fillet','chamfer','shell','hole','cut','pattern','mirror','pair','trio','side','bottom','square']:
    if shape=='R' and case in ['side','bottom','square']:continue
    if case in ['bottom','square','side'] and k==2:continue
    d=json.load(open(next(b.glob('*together*'))));I=d['items'];del I[4:]
    I[1]['plane']['offset']*=k
    if t=='a':
     m=copy.deepcopy(I[2]);m.update(id=10,name='Sketch 3',plane_link={'plane':9,'separate':False})
     h=copy.deepcopy(I[1]);h.update(id=9,name='Plane 2',plane={'offset':20*k,'base':'xz'})
     I[3]['loft']['sections']=[1,10,3];I[3:3]=[h,m]
    for i in I:
     if 'sketch' not in i:continue
     r=(8 if case=='square' else {1:8,3:15,10:11.5}[i['id']])*k
     if shape=='R':i['sketch']=dict(plane=i['sketch']['plane'],next_ids=[2,2,1],points=[dict(id=1,at=[0.,0.])],curves=[dict(id=1,number=1,type='circle',center=1,radius=r)],constraints=[],outlines=[dict(id=1,curves=[1])])
     else:
      s=i['sketch'];fac=r/s['points'][2]['at'][0]
      for v in s['points']:v['at']=[x*fac for x in v['at']]
      for c in s['constraints']:
       if 'value'in c:c['value']*=fac
    def add(n,j,**kw):
     i={u:I[-1][u] for u in ['position','rotation','color','visible']};i.update(id=j,name=n+' 1');i.update(kw);I.append(i)
    def pt(*v):return [x*k for x in v]
    def up(x,z):return dict(point=pt(x,40,z),normal=[0.,1.,0.])
    src=4
    if case in ['fillet','pair','trio']:
     add('Fillet',5,fillet=dict(source=4,radius=2*k,edges=[pt(0,0,4 if shape=='F' else 8)]),suppressed=False);src=5
    if case in ['chamfer','pair','trio','side','bottom','square']:
     xy=pt(0,40,15 if shape=='R' else 7.5)
     if case=='side' or (case in ['pair','trio'] and shape=='F'):xy=pt(11.5,20,5.75)
     if case=='bottom':xy=pt(0,0,4)
     if case=='square':xy=pt(0,40,4)
     add('Chamfer',6,chamfer=dict(source=src,size=k,edges=[xy]),suppressed=False);src=6
    if case=='shell':add('Shell',5,shell=dict(source=4,thickness=2*k,open=up(3,2)),suppressed=False)
    if case in ['hole','trio']:add('Hole',7,hole=dict(source=src,diameter=5*k,depth=None,at=up(0,0)),suppressed=False)
    if case=='cut':
     add('Box',5,shape=dict(type='box',width=4*k,height=50*k,depth=4*k),position=pt(0,20,0))
     add('Cut',6,combine=dict(mode='cut',inputs=[4,5]),suppressed=False)
    if case=='pattern':add('Linear Pattern',5,pattern=dict(source=4,whole_body=True,type='linear',axis='x',spacing=40*k,count=3),suppressed=False)
    if case=='mirror':add('Mirror',5,mirror=dict(source=4,whole_body=True,plane='yz',offset=20*k,keep=True),suppressed=False)
    save(shape+str(k)+t+case,d)
