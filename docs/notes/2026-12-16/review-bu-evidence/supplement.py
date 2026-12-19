from hand import *
with open(p/'extra.req','w') as f:
 for gl in ['W*-angle','Spin*','Huge*','Face','Double','Sliver']:
  for item in (p/'parts').glob(gl+'.solid'):print(item,json.load(open(item))['items'][-1]['id'],sep='\t',file=f)
for k in [1,2]:
 w,y,d,v,m,a,x,cy,z=hand('W30',k,'angle')
 c=cos(math.radians(37));s=sin(math.radians(37))
 print('Spin',k,w*c+d*s+260*k,y,d*c+w*s,3*v,3*m,3*a,10000+130*k+x*c+z*s,cy,z*c-x*s)
