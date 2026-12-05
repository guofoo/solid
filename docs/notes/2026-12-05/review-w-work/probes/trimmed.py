from parts import *
from oracles import G,nodes
from copy import deepcopy
T=json.loads((out/'truth.json').read_text())
def read(n):return json.loads((parts/(n+'.solid')).read_text())['items']
sphere=read('sphere-revolved-bore')[:2];torus=read('torus-revolved-arcs')
def cap(r,h):return pi*h*h*(r-h/3)
def theta_int(c,N):
 R=12;r=3
 def strip(t):
  rho=R+r*sin(t)
  ang=0 if c<=-rho else 2*pi if c>=rho else 2*pi-2*acos(c/rho)
  return 2*r*r*cos(t)**2*rho*ang
 cut=[-pi/2,pi/2]
 if R-r<abs(c)<R+r:cut.insert(1,asin((abs(c)-R)/r))
 def piece(lo,hi):
  return G(lambda v:strip((lo+hi+(hi-lo)*sin(v))/2)*cos(v)*(hi-lo)/2,-pi/2,pi/2,N)
 return sum(piece(lo,hi) for lo,hi in zip(cut,cut[1:]))
for axis in ['x','y','z']:
 for c in [0,3,-3,10,-10,11.9,-11.9]:
  idx='xyz'.index(axis);pos=[0.,0.,0.];pos[idx]=c+25
  v=cap(12,12+c);s=deepcopy(sphere)+[box(3,50,50,50,pos=pos),comb(4,2,3)]
  save('sphere-plane-'+axis+str(c),s,v,'kept spherical cap πh²(R−h/3), h=12+c',2*pi*12*(12+c)+pi*(144-c*c))
for c in [0,3,-3,9,10,12,14,-12,14.99]:
 pos=[c+25,0,0];v=theta_int(c,nodes(96));assert abs(v-theta_int(c,nodes(40)))<2e-9
 save('torus-plane-x'+str(c),torus+[box(3,50,50,50,pos=pos),comb(4,2,3)],v,'radial shells of torus, angular fraction for x≤c integrated with split at ρ=|c|')
for rot in [0,45]:
 # Direct boolean inner cavity. Both faces are exact surfaces of revolution.
 inner=deepcopy(sphere)
 inner[0]['id']=3;inner[1]['id']=4;inner[1]['revolve']['sketch']=3
 for p in inner[0]['sketch']['points']:p['at']=[v*5/12 for v in p['at']]
 inner[1]['rotation']=[rot,0,0];inner[1]['position']=[2,1,0]
 save('sphere-void-'+str(rot),sphere+inner+[comb(5,2,4)],4*pi/3*(12**3-5**3),'fully enclosed displaced sphere removed, 4π(R³−r³)/3',4*pi*(144+25))
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
