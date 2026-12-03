from window_common import *
def item(id,name,**attrs):
    return dict(id=id,name=name,position=[0,0,0],rotation=[0,0,0],color=[180,180,210],visible=True,**attrs)
for tag in ['approx-union','mesh-cylinder']:
    p=o/(tag+'.solid')
    if tag=='mesh-cylinder':
        os.environ['SOLID_ENGINE']='mesh';items=[item(1,'Cylinder 1',shape=dict(type='cylinder',radius=22.5,height=40.))]
    else:
        a=item(1,'Box 1',shape=dict(type='box',width=40.,height=20.,depth=30.))
        b=item(2,'Sphere 1',shape=dict(type='sphere',radius=12.));b['position']=[3.3,7.1,1.7]
        c=item(3,'Union 1',combine=dict(mode='union',inputs=[1,2]));items=[a,b,c]
    p.write_text(json.dumps(dict(format='solid-document',version=18,units='mm',next_id=len(items)+1,items=items)))
    with opened(p,tag) as w:
        n=items[-1]['name'];w.expect('button "'+n+'"');w.press(n)
        w.until('mass numbers available',lambda:'Mass ' in w.rc('ui','find','role=static_text'))
        if tag=='approx-union':w.until('triangles reason',lambda:'ball inside' in w.rc('ui','find','role=static_text'))
        t=w.rc('ui','find','role=static_text');print(tag,[l for l in t.splitlines() if any(x in l for x in ('mm3','volume','Mass ','mm2','approximate'))],flush=True)
        w.frame(tag)
