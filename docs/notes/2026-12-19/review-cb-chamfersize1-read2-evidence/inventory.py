from pathlib import Path
import re,math
for name in ['tr-docs','ma-docs']:
 ll=[line.split() for line in Path(name+'.log').read_text().splitlines() if line.startswith('grid')]
 print(name,len(ll),sum(row[1]=='true' for row in ll))
 for state in ['true','false']:
  bad=[];outside=[]
  for a in ll:
   if a[1]!=state:continue
   h,s=map(int,a[0][4:].split('_'));t=s/20;r=math.sqrt(400-h*h)
   hand=40*(400*(math.pi/2+math.asin(h/20))+h*r-(s*(h*(1-math.cos(t))+r*math.sin(t))+400*(t-math.sin(t)))/2)
   if abs(float(a[3])-hand)>float(a[4]):outside.append(a[0])
   if abs(float(a[6])-hand)>float(a[5])/2:bad.append(a[0])
  print(state,'outside',len(outside),'round',len(bad),bad)
