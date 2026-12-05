"""Review R, parts 3 and 4: parts the table does not build, each against a hand figure and the count said."""
import sys, json, re
from math import pi, sqrt, acos, cos, sin, radians
from design import *
from skew import show
import side
def H(i,src,at,dia,depth,**kw):
    h=hole(i,src,at,dia,depth); h['hole'].update(kw); return h
def lin(i,src,spacing,count,axis='x',name=None):
    return item(i,name or f'Row {i}',pattern=dict(source=src,type='linear',axis=axis,spacing=float(spacing),count=count,whole_body=False))
def circ(i,src,center,angle,count,axis='y',name=None):
    return item(i,name or f'Row {i}',pattern=dict(source=src,type='circular',axis=axis,center=list(center),angle=float(angle),count=count,whole_body=False))
def mir(i,src,offset,plane='yz',name=None):
    return item(i,name or f'Row {i}',mirror=dict(source=src,plane=plane,keep=True,offset=float(offset),whole_body=False))
def lens(r,d): return 0. if d>=2*r else 2*r*r*acos(d/(2*r))-(d/2)*sqrt(4*r*r-d*d)
def integ(f,a,b,n=20000):
    h=(b-a)/n; return h*(f(a)/2+f(b)/2+sum(f(a+k*h) for k in range(1,n)))
BLOCK=lambda: box(1,'Block',80,20,40,(0,10,0))
cases={}
def case(tag,items,hand,count,note=''): cases[tag]=(items,hand,count,note)
# --- part 4
case('tapped',[BLOCK(),H(2,1,(-20,20,0),4.2,8.,kind='Tapped',size='M5'),lin(3,2,20,3)],64000-3*pi*2.1**2*8,'3 of 3')
V1=integ(lambda z:4*sqrt(4-z*z)*sqrt(225-z*z),-2,2)
case('round-face-circular4',[item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.)),hole(2,1,(15,0,0),4.,None,(1.,0.,0.)),circ(3,2,(0,0,0),360,4)],pi*225*40-(2*V1-16*8/3),'2 of 4','0 and 180, 90 and 270 are one through bore each')
case('whole-turn-720x3',[BLOCK(),H(2,1,(-20,20,0),6.,5.),circ(3,2,(0,0,0),720,3)],64000-45*pi,'1 of 3','each step a whole turn: copies on the seed')
case('own-axis-360x4',[BLOCK(),H(2,1,(-20,20,0),6.,5.),circ(3,2,(-20,0,0),360,4)],64000-45*pi,'1 of 4','turned about its own axis')
case('circular-37',[BLOCK(),H(2,1,(-20,20,0),6.,5.),circ(3,2,(0,0,0),37,2)],64000-2*45*pi,'2 of 2')
grid=item(3,'Grid',pattern=dict(source=2,type='linear_grid',axis='x',spacing=20.,count=3,second_axis='z',second_spacing=15.,second_count=2,whole_body=False))
case('grid-3x2',[BLOCK(),H(2,1,(-20,20,0),6.,5.),grid],64000-6*45*pi,'6 of 6')
case('mirror-own-axis',[BLOCK(),H(2,1,(-20,20,0),6.,5.),mir(3,2,-20)],64000-45*pi,'1 of 2')
case('three-deep',[BLOCK(),H(2,1,(-30,20,-10),4.,6.),lin(3,2,20,2),lin(4,3,20,2,'z'),mir(5,4,0)],64000-8*24*pi,'8 of 8')
case('tangent-6',[BLOCK(),H(2,1,(-20,20,0),6.,5.),lin(3,2,6,3)],64000-3*45*pi,'3 of 3')
case('lens-4',[BLOCK(),H(2,1,(-20,20,0),6.,5.),lin(3,2,4,3)],64000-5*(27*pi-2*lens(3,4)),'3 of 3')
case('spacing-0',[BLOCK(),H(2,1,(-20,20,0),6.,5.),lin(3,2,0,3)],64000-45*pi,'1 of 3 or refused')
case('spacing-neg20',[BLOCK(),H(2,1,(-20,20,0),6.,5.),lin(3,2,-20,2)],64000-45*pi-22.5*pi,'2 of 2','copy centred on the outside edge x=-40: half a bore')
case('count-1',[BLOCK(),H(2,1,(-20,20,0),6.,5.),lin(3,2,20,1)],64000-45*pi,'1 of 1 or refused')
case('count-60',[BLOCK(),H(2,1,(-36,20,0),1.,2.),lin(3,2,1.2,60)],64000-60*pi*0.25*2,'60 of 60')
case('half-off-edge-through',[BLOCK(),H(2,1,(20,20,0),6.,None),lin(3,2,20,2)],64000-9*pi*20-4.5*pi*20,'2 of 2')
case('over-deep-pocket',[BLOCK(),box(2,'Pocket tool',10,8,10,(0,16,0)),item(3,'Pocket',combine=dict(mode='cut',inputs=[1,2])),H(4,3,(-20,20,0),4.,5.),lin(5,4,20,2)],64000-800-20*pi,'1 of 2')
case('next-nothing-next',[BLOCK(),box(2,'Tunnel tool',10,2,44,(-20,5,0)),item(3,'Tunnel',combine=dict(mode='cut',inputs=[1,2])),H(4,3,(-20,20,0),4.,None,end='next'),lin(5,4,20,2)],64000-800-4*pi*14,'1 of 2')
case('through-stepped',[BLOCK(),box(2,'Step',20,10,40,(20,25,0)),item(3,'Stepped',combine=dict(mode='union',inputs=[1,2])),H(4,3,(-20,20,0),4.,None),lin(5,4,20,3)],72000-2*pi*4*20,'2 of 3')
case('sink-wider-than-plate',[box(1,'Plate',60,4,30,(0,2,0)),H(2,1,(-10,4,0),3.,None,kind='Countersink',sink_diameter=12.,angle=90.),lin(3,2,20,2)],7200-2*pi*4/3*(36+12+4),'2 of 2')
case('seat-tangent-edge',[box(1,'Plate',60,10,30,(0,5,0)),H(2,1,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(3,2,36,2)],18000-82*pi,'2 of 2','copy seat r=4 at x=26 touches x=30')
case('cbore-overlap-5',[box(1,'Plate',60,10,30,(0,5,0)),H(2,1,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(3,2,5,2)],18000-(2*(32*pi-lens(4,5))+2*2.25*pi*4),'2 of 2')
case('cbore-overlap-3',[box(1,'Plate',60,10,30,(0,5,0)),H(2,1,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(3,2,3,2)],18000-(2*(32*pi-lens(4,3))+2*2.25*pi*4),'2 of 2','step over the other shaft, shafts tangent')
rr=lambda t:(4-t) if t<2.5 else 1.5
case('csink-overlap-5',[box(1,'Plate',60,10,30,(0,5,0)),H(2,1,(-10,10,0),3.,6.,kind='Countersink',sink_diameter=8.,angle=90.),lin(3,2,5,2)],18000-integ(lambda t:2*pi*rr(t)**2-lens(rr(t),5),0,6),'2 of 2')
case('cbore-overlap-1e-5',[box(1,'Plate',60,10,30,(0,5,0)),H(2,1,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(3,2,1e-5,2)],18000-(2*(32*pi)-lens(4,1e-5))*1-((2*(32*pi)-lens(4,1e-5))-(2*(32*pi)-lens(4,1e-5)))-(2*(2.25*pi)-lens(1.5,1e-5))*4-(2*(32*pi)-lens(4,1e-5)),'2 of 2','hand recomputed below')
# --- part 3: older Holes (no pick_names) whose point is off the face by these distances
for thick,name in ((1.,'plate1'),(500.,'block500')):
    for off in (1.9,2.1,-1.9,-2.1,-9.9,-10.1):
        if thick==1. and off<-1: continue
        top=thick; y=top+off
        items=[box(1,'Stock',80,thick,40,(0,thick/2,0)),H(2,1,(-20,y,0),4.,0.5),lin(3,2,20,2)]
        ok=abs(off)<=2 or (off<0 and -off<=10)
        case(f'legacy-{name}-{off:g}',items,80*thick*40-2*4*pi*0.5 if ok else None,'2 of 2' if ok else 'refused',f'seed {off:+g} mm from the top along its axis')
def hand_fix():
    # cbore 1e-5: seats union area + shafts union area, depth 2 and 4
    d=1e-5; seat=2*16*pi-lens(4,d); shaft=2*2.25*pi-lens(1.5,d)
    it=cases['cbore-overlap-1e-5']; cases['cbore-overlap-1e-5']=(it[0],18000-(2*seat+4*shaft),it[2],it[3])
hand_fix()
def run(tag):
    items,hand,count,note=cases[tag]; p=fixture(tag,items); rowname=items[-1]['name']
    with opened(p,tag) as w:
        val,about,status=show(w,rowname); rows=[b for b in w.buttons() if b.startswith(rowname)]
        cpu=subprocess.run(['ps','-o','time=','-p',str(w.p.pid)],capture_output=True,text=True).stdout.strip()
        ok=(hand is not None and val!='failed' and abs(float(val)-hand)<=(0.051 if about else 0.0011*max(1,10**(-len(val.split('.')[-1])+3))))
        print('PART',tag,'hand',None if hand is None else round(hand,4),'window',('about ' if about else '')+val,'row',rows,'expect',count,'MATCH' if ok else 'CHECK','cpu',cpu,'|',status,'|',note,flush=True)
        saved(w)
if __name__=='__main__':
    for t in (sys.argv[1:] or list(cases)):
        if t.endswith('*'): [wrap(run,k) for k in cases if k.startswith(t[:-1])]
        else: wrap(run,t)
