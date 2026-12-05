"""Review R part 4: a counterbore and a countersink seeded on a round face, under a Circular Pattern of 4."""
from part4 import *
Vc=integ(lambda z:2*sqrt(16-z*z)*(sqrt(225-z*z)-13),-4,4)
one=Vc+16*pi
cyl=lambda: item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.))
cbore=lambda: H(2,1,(15,0,0),4.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.); 
cbore_h=lambda: (lambda h:(h['hole']['at'].update(normal=[1.,0.,0.]),h)[1])(cbore())
case('roundseat-cbore-alone',[cyl(),cbore_h()],pi*225*40-one,'-')
case('roundseat-cbore-circ4',[cyl(),cbore_h(),circ(3,2,(0,0,0),360,4)],pi*225*40-4*one,'4 of 4')
if __name__=='__main__':
    print('HAND one hole',one,'Vc',Vc)
    for t in sys.argv[1:] or ('roundseat-cbore-alone','roundseat-cbore-circ4'): wrap(run,t)
case('roundseat-cbore-liny',[cyl(),cbore_h(),lin(3,2,10,2,axis='y')],pi*225*40-2*one,'2 of 2')
def csink_h():
    h=H(2,1,(15,0,0),4.,6.,kind='Countersink',sink_diameter=8.,angle=90.); h['hole']['at']['normal']=[1.,0.,0.]; return h
case('roundseat-csink-circ4',[cyl(),csink_h(),circ(3,2,(0,0,0),360,4)],0,'4 of 4')
case('roundseat-csink-alone',[cyl(),csink_h()],0,'-')
