from math import *
from pathlib import Path
import os,re
d=Path(os.environ['REVIEW'])/'parts'
data=(d/'bare-taper.step').read_text()
for n,t in [('nano',1e-9/60),('micro',1e-6/60),('ten',radians(1e-5)),('twisted',.15),('large',0)]:
 def change(m):
  i=int(m[1])
  x,y,z=map(float,m[2].split(','))
  # section point at h=80 for the same dimensionless width fraction
  if y!=0:
   u=y/80; a=30*x*u/(16+.175*y); b=30*z*u/(16+.175*y)
   x,z=x+a*(cos(t)-1)+b*sin(t),z+b*(cos(t)-1)-a*sin(t)
  k=10 if n=='large' else 1
  return f"#{i}=CARTESIAN_POINT('',({x*k:.15f},{y*k:.15f},{z*k:.15f}));"
 s=re.sub(r"#(\d+)=CARTESIAN_POINT\('',\(([^)]+)\)\);",change,data)
 (d/('double-'+n+'.step')).write_text(s)
 print(n,t,80/3*(512+960*cos(t)+1800)*(1000 if n=='large' else 1))
