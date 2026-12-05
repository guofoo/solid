"""Review R part 4, second set: three sketch points with one off the part; a seat over a fillet; round trips."""
import sys
from part4 import *
import side, roundtrip
def three_points(count,spacing):
    sk,stock,h,row=side.multipoint(count,spacing)
    sk['sketch'].update(next_ids=[4,1,1],points=[dict(id=1,at=[-14.,5.]),dict(id=2,at=[-4.,-5.]),dict(id=3,at=[30.,0.])])
    return [sk,stock,h,row]
case('three-points-one-off',three_points(2,14),24000-4*80*pi,'4 of 6','points x=-14,-4,30; copies +14')
case('three-points-seed',three_points(2,14)[:3],24000-2*80*pi,'2 of 3 (the Hole itself)')
F=lambda: [box(1,'Plate',60,10,30,(0,5,0)),item(2,'Fillet 1',fillet=dict(source=1,radius=3.,edges=[[30.,10.,0.]]))]
fil=9*(1-pi/4)*30
case('seat-over-fillet',F()+[H(3,2,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(4,3,34,2)],18000-fil-41*pi,'1 of 2','copy seat 20..28 over the fillet from x=27')
case('seat-before-fillet',F()+[H(3,2,(-10,10,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(4,3,32,2)],18000-fil-82*pi,'2 of 2','copy seat 18..26, fillet from x=27')
if __name__=='__main__':
    for t in sys.argv[1:]:
        if t.startswith('rt:'): wrap(roundtrip.run,t[3:])
        else: wrap(run,t)
from math import cos, sin, radians
def tilted(tag, rot, c, local_axis):
    a=radians(30); c=list(c)
    if rot=='x': R=lambda p:(p[0],p[1]*cos(a)-p[2]*sin(a),p[1]*sin(a)+p[2]*cos(a)); r=[30.,0.,0.]
    else: R=lambda p:(p[0]*cos(a)-p[1]*sin(a),p[0]*sin(a)+p[1]*cos(a),p[2]); r=[0.,0.,30.]
    off=R((-20.,10.,0.) if rot=='x' else (0.,10.,-12.)); n=R((0.,1.,0.))
    b=box(1,'Block',80,20,40,c); b['rotation']=r
    h=hole(2,1,tuple(c[i]+off[i] for i in range(3)),6.,5.,n)
    case(tag,[b,h,lin(3,2,20 if rot=='x' else 12,3,local_axis)],64000-3*45*pi,'3 of 3','plate turned 30 degrees, far from the origin, copies along an axis in the face')
tilted('tilt-x-far','x',(1000.123,500.789,-700.456),'x')
tilted('tilt-z-far','z',(1000.123,500.789,-700.456),'z')
