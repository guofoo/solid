from pathlib import Path
import re,collections,math,os
root=Path(__file__).parent
import csv,math,collections,pathlib
from collections import Counter
p=pathlib.Path(__file__).parent
data=list(csv.DictReader((p/'raw.tsv').open(),delimiter='\t'))
data.extend(csv.DictReader((p/'extra.tsv').open(),delimiter='\t'))
for row in data:
 if not row.get('reason') and not row.get('shown'):continue
 row['parallel']=row['geometry']!='tilt'
 row['separated_parallel']=row['geometry'] not in ['same','tilt']
 row['outcome']='invalid' if not row['separated_parallel'] else 'available' if row['shape'] in ['circle','rect'] or row['r2']=='8' and row['off']=='false' else 'shape-limited'
 row['notice']=''
 def side(route):return -1 if route in ['face-','direct-','in-','out-','mid-'] else 1
 n1,n2=side(row['route1']),side(row['route2'])
 row['normal_relation']='perpendicular' if not row['parallel'] else 'same direction' if n1==n2 else 'inward' if n1*(float(row['h2'])-float(row['h1']))>0 else 'outward'
 row['exact_geometry_exists']=row['separated_parallel']
 row['frame_only_loss']=row['state']=='approx' and row['outcome']=='available'
 row['word_source']='model + app format' 
 row['bar']='Loft 1: 2 sections: '+', '.join('Sketch '+i for i in row['order'].split(','))
 row['build']=''
 row['details']=row['bar'][8:]
 if row['state']=='refused':
  row['bar']=row['reason'];row['details']='Selected 2 objects: Sketch 1, Sketch 2';continue
 if row['state']=='approx':
  row['build']='approximate: '+row['reason']
 step=max(.001,10**math.ceil(math.log10(2*float(row['error'])))) if float(row['error']) else .001
 row['step']=step
 if not row['hand']:continue
 row['raw_delta']=round(float(row['raw'])-float(row['hand']),8)
 row['delta']=round(float(row['shown'])-float(row['hand']),8)
 row['bad']=abs(row['delta'])>step+1e-7
def count(*keys,subset=data):
 print(keys,Counter(tuple(row.get(k) for k in keys) for row in subset))
count('state','outcome');count('reason');count('axis1','state');count('shape','state','bad');count('geometry','state');count('named_faces','named_edges','state')
for state in ['approx','exact']:
 for shape in ['circle','rect','arc','slot']:
  rows=[r for r in data if r['state']==state and r['shape']==shape and r.get('mid_error')]
  if not rows:continue
  print(state,shape,'max dev',max(float(r['mid_error']) for r in rows),'min samples',min(int(r['midpoints']) for r in rows),'max abs raw',max(abs(r['raw_delta']) for r in rows),'max abs shown/step',max(abs(r['delta'])/r['step'] for r in rows))
for r in [r for r in data if r.get('bad')][:3]:print(r)
if len(data)==14160:
 with (p/'table.tsv').open('w') as f:
  out=csv.DictWriter(f,list(dict.fromkeys(k for r in data for k in r)),delimiter='\t')
  out.writeheader();out.writerows(data)
assert len(data)==14160
keys=['axis1','route1','axis2','route2','shape','r2','off']
assert len({tuple(r[k] for k in keys) for r in data})==len(data)
assert all((r['state']=='refused')==(r['outcome']=='invalid') for r in data)
assert not any(r.get('bad') for r in data)
assert all(float(r['mid_error'])<0.011 and int(r['midpoints'])>0 for r in data if r['state']!='refused')
assert all(r['state']!='exact' or r['outcome']=='available' for r in data)
count('reason','outcome')
count('geometry','outcome','state')
count('shape','outcome','state')
count('axis1','outcome','state')
count('h1','h2')
for axis in ['Front','Top','Right']:
 routes=['base','zero','+','-','moved','face+','direct+','mid+','in+','out+','face-','direct-','mid-','in-','out-','turn','shift']
 sub=[r for r in data if r['axis1']==axis and r['axis2']==axis]
 with (root/(axis+'.tsv')).open('w') as file:
  print('first / second',*routes,sep='\t',file=file)
  for a in routes:
   states=[]
   for b in routes:
    rows=[r for r in sub if r['route1']==a and r['route2']==b]
    assert len(rows)==16
    count_exact=sum(r['state']=='exact' for r in rows)
    states.append('10 exact' if count_exact==10 else dict(same='coplanar',flip='flip',turn='turn',aligned='origin' if 'path between' in rows[0]['reason'] else 'encoding')[rows[0]['geometry']])
    assert count_exact in [0,10]
   print(a,*states,sep='\t',file=file)
print('control check')
for name,route in [('arc-face--true','face-'),('arc-turn-true','turn'),('arc-+-true','+'),('arc-shift-true','shift')]:
 r=next(row for row in data if row['axis1']==row['axis2']=='Front' and row['route1']=='base' and row['route2']==route and row['shape']=='arc' and row['r2']=='15' and row['off']=='true')
 t=(root/(name+'.ui')).read_text()
 print(name,[(k,r[k]) for k in ('measure','mass','area','details','build') if r[k] not in t])
for r in data:
 if r['axis1']==r['axis2']=='Front' and r['route1']=='zero' and r['route2']=='face-' and r['off']=='false':
  print('h80',r['shape'],r['r2'],r['raw'],r['shown'],r['hand'])
def area(r):
 return math.pi*r*r if r<=10 else 2*(10*math.sqrt(r*r-100)+r*r*math.asin(10/r))
for n in [10000,100000]:
 print('cut',n,80000-sum(area(8+7*i/n)*(1 if i in (0,n) else 2 if i%2==0 else 4) for i in range(n+1))*40/(3*n))
for r in (8,15):
 for h in (20,40,80,120):
  print('hand',r,h,*[round(h*k*(64+8*r+r*r)/3,6) for k in (math.pi,2,1+math.pi/4,2+math.pi/2)])

count('normal_relation','state')
count('geometry','reason',subset=[r for r in data if r['frame_only_loss']])
for key in ('Front','Top','Right'):
 print(key,Counter(v for line in (root/(key+'.tsv')).read_text().splitlines()[1:] for v in line.split('\t')[1:]))
for shape in ['circle','rect','slot','arc']:
 for route in ['+','face-','turn','shift']:
  r=next(r for r in data if r['axis1']==r['axis2']=='Front' and r['route1']=='moved' and r['route2']==route and r['shape']==shape and r['r2']=='15' and r['off']=='false')
  print(shape,route,r['state'],r['raw'],r['shown'],r['hand'],r['mid_error'])
