from side2 import *
# All use the same independently integrated meridional geometry; the boolean never enters the reference.
for axis,rot,pos in [('axial',(0,0,0),(6,0,0)),('transverse',(90,0,0),(0,6,0)),('oblique',(0,0,45),(0,0,6)),('pole',(90,0,0),(0,10,0))]:
 r=1.5;d=10 if axis=='pole' else 6
 def sphere_cut(t):
  u=r*sin(t);width=r*cos(t)
  return 2*width**2*simpson(lambda s:sqrt(144-(d+u)**2-(width*s)**2),-1,1,64)
 cut=simpson(sphere_cut,-pi/2,pi/2,512)
 save('ball-trim-'+axis,sphere+[cyl(3,r,50,pos=pos,rot=rot),comb(4,2,3)],4*pi*12**3/3-cut,'integrate the sphere chord over the displaced drill disc')
for name,c in [('outer',12),('seam',12.5),('inner',11)]:
 A,r,R=12,1,3
 def torus_cut(t):
  dx=r*sin(t);w=r*cos(t)
  return 2*w**2*simpson(lambda u:sqrt(max(0,R*R-(hypot(c+dx,w*u)-A)**2)),-1,1,64)
 cut=simpson(torus_cut,-pi/2,pi/2,512)
 save('torus-side-'+name,ring+[cyl(3,r,20,pos=(c,0,0)),comb(4,2,3)],2*pi**2*A*R**2-cut,'integrate the vertical torus chord over an offset drill disc')
# An axially inclined flat-ended cylinder through the long stock. The linear coordinate change has Jacobian 1/sin(theta).
def inter_general(a,b,d):
 lo,hi=max(-a,d-b),min(a,d+b)
 if hi<=lo:return 0.
 return simpson(lambda t:4*sqrt(max(0,a*a-((hi+lo)/2+(hi-lo)/2*sin(t))**2)*max(0,b*b-((hi+lo)/2+(hi-lo)/2*sin(t)-d)**2))*(hi-lo)/2*cos(t),-pi/2,pi/2,8192)
for angle,d in [(30,4),(30,7.99999),(45,8),(67,8.00001),(67,6),(15,2),(45,11.98),(90,9.25),(30,0)]:
 name='inclined-'+str(angle)+'-'+str(d); R=10;r=2;v=pi*100*120-inter_general(R,r,d)/sin(radians(angle))
 save(name,[cyl(1,R,120),cyl(2,r,180,pos=(0,0,d),rot=(0,0,angle)),comb(3,1,2)],v,'120π10² minus intersection of inclined cylinders, common chord area divided by sin(angle)')
# Sequence of edge fillets with two radii. The second follows the tangent chain around the first edge.
# First r4 along x, a rounded 20×30 end section S. Select the end perimeter to round at r2.
# Here the selected edges of x=20 form a full end rim; inward parallel sections are S⊖disk(d)
# with sharp vertices mitered and the r4 corner offset to r4-d.
def endarea(d):
 return (20-2*d)*(30-2*d)-(1-pi/4)*(4-d)**2
first=[box(1,40,20,30),feature(2,'fillet',1,radius=4,edges=[[0,10,15]])]
picks=[[20,-10,0],[20,0,-15],[20,10,0],[20,0,15]]
# d=2−sqrt(4−u²) with u=2sin(t) over the r2 end layer.
v=38*endarea(0)+simpson(lambda t:endarea(2-2*cos(t))*2*cos(t),0,pi/2)
save('two-radii-chain',first+[feature(3,'fillet',2,radius=2,edges=picks)],v,'38·A(0) plus end parallel-section integral, A(d)=(20−2d)(30−2d)−(1−π/4)(4−d)²')
# Deliberately add separate planar end rounds simultaneously on three mutually perpendicular edges; spherical octant.
edges=[[0,10,15],[20,0,15],[20,10,0]]
def triple(x,y,z,r):
 # Start with the same corner of fully-rounded Minkowski box, extend on negative sides.
 # Equivalent to one octant of a 2x by 2y by 2z box with every edge rounded r.
 return rounded_volume(2*x,2*y,2*z,r)/8
save('trihedral-ball-patch',[box(1,40,20,30),feature(2,'fillet',1,radius=3,edges=edges)],triple(40,20,30,3),'one octant of a fully rounded 80×40×60 box')
# A centred counterbore on a straight stock has exact three-stage area; repeat into side wall.
for d in [1e-5,.002,.02]:
 c=10-d
 # plate x=+15, counterbore radius5; move its centre so counterbore breaks out by d.
 c=10+d
 h=hole(2,1,4,(c,10,0),(0,1,0))
 h['hole'].update(kind='Counterbore',bore_diameter=10,bore_depth=6)
 save('seat-'+str(d),[box(1,30,20,30),h],18000-14*pi*4-6*(pi*25-segment(5,15-c)),'through shaft 4, seat diameter 10 and depth 6, clip circular segment at side',version=36)
store()
