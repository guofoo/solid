from pathlib import Path
from math import *
import json,runpy,sys
from oracles import G,nodes
q=runpy.run_path(str(Path(__file__).with_name('gate-truth.py')))
n=nodes(64);pi2=2*pi
doc=json.load(open('crates/model/tests/fixtures/by-hand-5/cap.solid'))['items']
points=[p['at'] for p in doc[0]['sketch']['points'][:6]]
p,q0=points[:2]
phi=atan2(p[1]-q0[1],q0[0]-p[0]);r0,y0=p
nom=[(0,0),(50,0),(50,8),(20,8),(20,38),(0,38)]
dev=max(dist((r0+r*cos(phi)+y*sin(phi),y0-r*sin(phi)+y*cos(phi)),v) for (r,y),v in zip(nom,points))
# Mean-y integral of the rounded and chamfered meridian, splitting at its four end heights.
def outside(y):
 if y<=7:return 50
 if y<=8:return 57-y
 if y<=10:return 22-sqrt(max(0,4-(y-10)**2))
 if y<=37:return 20
 return 57-y
# Fillet uses theta to remove the sqrt endpoint in the integrals.
def sections(f):
 return G(lambda y:f(y,outside(y)),0,7,n)+G(lambda y:f(y,outside(y)),7,8,n)+G(lambda t:f(10-2*cos(t),22-2*sin(t))*2*sin(t),0,pi/2,n)+G(lambda y:f(y,20),10,37,n)+G(lambda y:f(y,57-y),37,38,n)
A=sections(lambda y,r:r);my=sections(lambda y,r:y*r);mr=sections(lambda y,r:r*r/2)
delta=2*pi*((cos(phi)-1)*mr+sin(phi)*my+r0*A)
r=doc[2]['sketch']['curves'][1]['radius']
dr=15*pi*(15-r)*(15+r)
base=q['cap'](16384)
print('tilt',phi,'max vertex residual from rigid planar rotation',dev,'area meridian and first moments',A,my,mr,'nominal',base,'saved revolve correction',delta,'saved blind radius correction',dr,'estimate',base+dr+delta)
print('if counterbore starts on flange top, tilt leaves thickness unchanged to first order. If it starts at y=8: delta bounded by',4*pi*(5.5**2-3.3**2)*((40+5.5)*abs(sin(phi))+abs(y0)))
# A rigid displacement of the material/void boundary by d moves a cut by at most d times the affected area to first order.
# Only remaining contacts are the four counterbores, the radial cut and the two undersurface cuts in the stock.
# At r<26.5 stock bottom is under y=0. Their extrude heights and axes are from the document.
print('radial cutter conservative axial displacement times two projected disks',2*pi*4*(40*abs(sin(phi))+dev))
