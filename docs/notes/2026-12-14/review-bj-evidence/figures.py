import os,json, math
from pathlib import Path
P=Path(os.environ['REVIEW'])/'parts'
def item(i,name,**kw):
    return dict(id=i,name=name,position=[0.,0.,0.],rotation=[0.,0.,0.],color=[190,150,120],visible=True,**kw)
def write(name,items):
    (P/(name+'.solid')).write_text(json.dumps(dict(format='solid-document',version=26,units='mm',next_id=len(items)+1,items=items),indent=1))
def extrude(coords,curves):
    points=[dict(id=k+1,at=p) for k,p in enumerate(coords)]
    lines=[]
    counts={'line':0,'arc':0}
    for a,b,*rest in curves:
        kind='arc' if rest else 'line'
        counts[kind]+=1
        data=dict(center=rest[0],start=a,end=b,clockwise=False,through=rest[1]) if rest else dict(a=a,b=b)
        lines.append(dict(id=len(lines)+1,number=counts[kind],type=kind,**data))
    sketch=dict(plane='xz',next_ids=[len(points)+1,len(lines)+1,1],points=points,curves=lines,constraints=[],outlines=[dict(id=1,curves=list(range(1,len(lines)+1)))])
    return [item(1,'Sketch 1',sketch=sketch),item(2,'Extrude 1',extrude=dict(sketch=1,height=12.,both=False,draft=0.))]
area=4-math.pi
centroid=2*(10-3*math.pi)/(12-3*math.pi)
def compute(name,volume,straight,curve,r):
    length=straight+r*curve
    print(name,'base',volume,'run',length,'F',volume-area*(length-curve*centroid),'C',volume-0.5*(length-curve/3))
r=9.
d=27.
loop=extrude([[-d,-r],[d,-r],[d,r],[-d,r],[d,0],[-d,0]],[(1,2),(2,3,5,[d+r,0]),(3,4),(4,1,6,[-d-r,0])])
write('oval',loop)
other=item(3,'Other stock',shape=dict(type='box',width=13.,height=14.,depth=11.))
other['position']=[60.,0.,0.]
write('twins',loop+[other])
v=(4*d*r+math.pi*r*r)*12
for n in [1,2]: compute(f'oval{n}',v,4*d*n,n*2*math.pi,r)
half=extrude([[0,-r],[d,-r],[d,r],[0,r],[d,0]],[(1,2),(2,3,5,[d+r,0]),(3,4),(4,1)])
write('half',half)
for angle in [0,0.02,1,2.95,3.05,4]:
    a=math.radians(angle)
    x=35*math.tan(a)
    width=r+x
    profile=extrude([[-width,0],[width,0],[r,35],[-r,35],[0,35]],[(1,2),(2,3),(3,4,5,[0,35+r]),(4,1)])
    name='nose'+str(angle)
    write(name,profile)
    v=((width+r)*35+math.pi*r*r/2)*12
    # For sloped faces these are ideal perpendicular sweeps only. The adjacent surfaces trim the ends. Use measured midpoint gaps for the count.
    compute(name,v,(2 if angle<3 else 1)*35/math.cos(a),math.pi if angle<3 else 0,r)
    if angle==0: compute('alone',v,2*r,0,r)
stock=item(1,'Box 1',shape=dict(type='box',width=74.,height=14.,depth=48.))
post=item(2,'Cylinder 1',shape=dict(type='cylinder',radius=8.,height=12.))
post['position']=[5.,13.,16.]
write('fork',[stock,post,item(3,'Union 1',combine=dict(mode='union',inputs=[1,2]))])
print('fork',74*14*48+math.pi*64*12,74+math.tau*8)
for radius in [2,3,4]:
    print('lug R',radius,2*(10-radius+30-radius)+math.pi*(radius+20))
print('lug suppression',10,'after insertion',38+math.pi+28+20*math.pi+30, 'full lug',2*8+math.pi*2+56+20*math.pi)
