from pathlib import Path
import os,itertools
os.chdir(Path(__file__).parent)
for mode in ['M','N']:
 with open('loft'+mode,'w') as f:
  for k in [1,.5,2]:
   for x in [0,10**6,10**8]:
    for j in range(10,61):print('loft',mode,k,x,j/20,3,30,15,file=f)
 with open('cyl'+mode,'w') as f:
  for d in [10**6,1000,10000,100000,10**7]:
   for dx,dy,dz in [(1,0,0),(0,1,0),(0,0,1),*itertools.product([1,-1],repeat=3)]:
    for t in [2,1,3]:print('cyl',mode,d*dx,d*dy,d*dz,t,file=f)
