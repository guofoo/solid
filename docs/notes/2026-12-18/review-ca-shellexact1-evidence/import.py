from pathlib import Path
import re,os
d=Path(os.environ['REVIEW'])/'parts'
for label in ('bare','double'):
 for kind in ('straight','taper'):
  text=(d/(label+'.step')).read_text()
  control={}
  for i,xyz in re.findall(r"#(\d+)=DIRECTION\('',\(([^)]+)\)\);",text):
   control[int(i)]=list(map(float,xyz.split(',')))
  new=1000
  for raw,i in re.findall(r"(#(\d+)=PLANE\('',#\d+\);)",text):
   nx,ny,nz=control[int(i)-3]
   if abs(ny)>.9:continue
   inner=ny>0
   # map increasing u up the loft, increasing v along the side, cross product outward
   if inner:continue
   pts=[]
   for y in (-1.,81.):
    for q in (-1.,1.):
     w=16+.175*y;h=8+.0875*y
     if abs(nx)>.9:
      x,z=(1 if nx>0 else -1)*w,(1 if nx>0 else -1)*q*(17 if kind=='straight' else h*1.1)
     else:
      x,z=-(1 if nz>0 else -1)*q*(34 if kind=='straight' else w*1.1),(1 if nz>0 else -1)*h
     pts.append(f"#{new}=CARTESIAN_POINT('',({x},{y},{z}));")
     new+=1
   text=text.replace(raw,'\n'.join(pts)+f"\n#{i}=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#{new-4},#{new-3}),(#{new-2},#{new-1})),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);")
  (d/(label+'-'+kind+'.step')).write_text(text)
