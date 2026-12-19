from decimal import Decimal as D,getcontext
import json,os,subprocess,math,csv,sys,collections,itertools
from pathlib import Path
getcontext().prec=55
P=Path(__file__).parent
R=Path(os.environ['R'])
N=Path(os.environ['M'])/'docs/notes/2026-12-19/review-bu-aboutdigits1-read4-evidence/parts'
names=['+X','-X','+Y','-Y','+Z','-Z']
def fmt(x):
 if isinstance(x,D):return format(x.normalize(),'f')
 return str(x)
def join(x):return ','.join(map(fmt,x))
def replay():
 bad={r[0] for f in ['own','neighbors','small'] for r in csv.reader(open(R/(f+'-h-results.tsv')),delimiter='\t') if len(r)==7 and D(r[-1])>D('1.000001')}
 named={f.name.split('.solid')[0]:f for f in N.glob('*.solid.unchecked')}
 assert len(bad)==24 and len(named)==8
 for name in sorted(bad|set(named),key=lambda n:(n!='height120000001_13',n!='height120000000_13',n)):
  path=R/'parts'/(name+'.solid')
  if name in named:
   assert path.read_bytes()==named[name].read_bytes()
   path=named[name]
  box,shell=json.loads(path.read_text(),parse_float=D,parse_int=D)['items']
  size=[box['shape'][s] for s in ['width','height','depth']]
  mask=sum(1<<(2*i+(v<0)) for p in shell['shell']['open'] for i,v in enumerate(p['normal']) if v)
  yield name,('named' if name in named else '')+('BU24' if name in bad else ''),size,shell['shell']['thickness'],mask,'doc\t'+str(path)+'\t2',shell['position']
def classes():
 for s in map(D,[10,100,1000,10000,99998,99999,100000,100001,100002,10**6,10**7,10**8,10**9]):
  for shape,ratio in [('cube',[1,1,1]),('block',[1,'1.2','0.6']),('slab',[1,1,'0.01']),('tri',[1,1,1]),('hex',[1,1,1]),('L',[1,1,1])]:
   size=[s*D(x) for x in ratio];prism=shape in ['tri','hex','L']
   for i,t in enumerate([D('.05'),D('.06'),D('.1'),D(1),min(size)/100]):
    for mask in ([12] if prism else sorted(range(1,64),key=lambda x:(bin(x).count('1'),x))):
     yield f'{shape}-{s}-{i}-{mask}',shape,size,t,mask,None,[D(0)]*3
 for h,t,mask in itertools.product(range(119999996,120000005),map(D,['.05999999','.06']),[12,13,29,61]):
  yield f'edge-{h}-{t}-{mask}','edge',list(map(D,[100000000,h,60000000])),t,mask,None,[D(0)]*3
def boxtruth(size,t,mask,pos):
 gap=[D(0) if mask>>i&1 else t for i in range(6)]
 inside=[size[i]-sum(gap[2*i:2*i+2]) for i in range(3)]
 spans=size[:];vol=math.prod(size)-math.prod(inside);area=D(0);centre=pos[:];planes={}
 for i in range(3):
  j,k=(i+1)%3,(i+2)%3
  for a in [2*i,2*i+1]:
   n=[0,0,0];n[i]=(-1)**a
   planes[names[a]]=(n,size[i]/2)
   if gap[a]:
    planes['i'+names[a]]=(n,size[i]/2-t)
    if gap.count(t)==1:spans[i]=t
   area+=size[j]*size[k]+(1 if gap[a] else -1)*inside[j]*inside[k]
  if vol:centre[i]-=(gap[2*i+1]-gap[2*i])*math.prod(inside)/(2*vol)
 return (spans,vol,area,centre) if min(inside)>0 and vol>0 else None,planes,[]
def prismtruth(shape,size,t):
 w,h,d=size
 verts={'tri':[(0,0),(4,0),(0,4)],'hex':[(0,2),(1,0),(3,0),(4,2),(3,4),(1,4)],'L':[(0,0),(4,0),(4,2),(2,2),(2,4),(0,4)]}[shape]
 p=[((x-2)*w/4,(y-2)*d/4) for x,y in verts]
 def edges(p):return zip(p,p[1:]+p[:1])
 planes={};lines=[]
 for i,((x,y),(u,v)) in enumerate(edges(p)):
  l=((u-x)**2+(v-y)**2).sqrt();a,b=(v-y)/l,(x-u)/l;r=a*x+b*y
  lines.append((a,b,r-t))
  for pre,offset in [('',r),('i',r-t)]:planes[pre+str(i)]=([a,0,-b],offset)
 q=[]
 for (a,b,c),(e,f,g) in edges(lines[-1:]+lines[:-1]):
  det=a*f-e*b;q.append(((c*f-g*b)/det,(a*g-e*c)/det))
 def figures(p):
  s=m=n=l=D(0)
  for (x,y),(u,v) in edges(p):
   z=x*v-y*u;s+=z/2;m+=(x+u)*z/6;n+=(y+v)*z/6;l+=((u-x)**2+(v-y)**2).sqrt()
  return s,m,n,l
 S,X,Y,L=figures(p);s,x,y,l=figures(q)
 return (size,(S-s)*h,(L+l)*h+2*(S-s),[(X-x)/(S-s),D(0),(y-Y)/(S-s)]),planes,list(itertools.chain(*p))
fields='id group W H D t mask route state sentence size V stepV rawV doubtV A stepA rawA doubtA rawC C stepC doubtC faces triangles handSize handV handA handC planesWithArea missing offWritten offDoubt verdict'.split()
def probe(proc,cell):
 name,group,size,t,mask,cmd,pos=cell
 prism=group in ('tri','hex','L')
 truth,planes,pts=prismtruth(group,size,t) if prism else boxtruth(size,t,mask,pos)
 if cmd is None:cmd='\t'.join(map(fmt,['prism' if prism else 'box',*size,t,mask,*pts]))
 print(cmd,file=proc.stdin,flush=True)
 for route in ['new','for_command','mesh_only']:
  line=proc.stdout.readline().rstrip('\n').split('\t')
  assert len(line) in (2,18),line
  vals=[name,group,*size,t,mask,route,*line[:17]]
  row=dict(zip(fields,map(fmt,vals)))
  if truth:
   spans,vol,area,c=truth
   row.update(handSize=join(spans),handV=fmt(vol),handA=fmt(area),handC=join(c))
  if line[0]=='fail':
   row['verdict']='failed with a sentence'
   yield row,None
   continue
  tris=json.loads(line[-1])
  eps=max(1e-8,32*math.ulp(float(max(size))))
  areas={}
  for k,(n,r) in planes.items():
   a,b,g=map(float,n);r=float(r);total=0.
   for tri in tris:
    if all(abs(a*x+b*y+g*z-r)<=eps for x,y,z in tri):
     (x,y,z),(u,v,w),(l,m,o)=tri
     total+=math.hypot((v-y)*(o-z)-(m-y)*(w-z),(w-z)*(l-x)-(o-z)*(u-x),(u-x)*(m-y)-(v-y)*(l-x))/2
   if total:areas[k]=total
  row['planesWithArea']=' '.join(k+'='+str(v) for k,v in areas.items())
  missing=[k for k in planes if k not in areas and (k.startswith('i') or 'i'+k in planes)]
  row['missing']=join(missing)
  if missing:verdict='walls missing'
  elif not truth:verdict='invalid built'
  else:verdict='right to a step'
  if truth:
   off=[s for s,x,y in zip('XYZ',row['size'].split(','),spans) if abs(D(x)-y)>D('.001')]
   outside=[]
   if row['V']!='NA':
    for k,hand in [('V',vol),('A',area),('C',c)]:
     actual=row['raw'+k].strip('[]').split(',')
     for j,(x,y,z) in enumerate(zip(row[k].split(','),hand if k=='C' else [hand],actual)):
      label=k+('xyz'[j] if k=='C' else '')
      if abs(D(x)-y)>D(row['step'+k]):off.append(label)
      if abs(D(z)-y)>D(row['doubt'+k]):outside.append(label)
   row['offWritten']=join(off);row['offDoubt']=join(outside)
   if off and not missing:verdict='off outside its doubt' if set(off)&set(outside+list('XYZ')) else 'off within its doubt'
  row['verdict']=verdict
  yield row,line[-1]
def run(table,cells,proc):
 counts=collections.Counter()
 with open(P/('stage1_'+table+'.tsv'),'w',buffering=1) as f:
  writer=csv.DictWriter(f,fields,delimiter='\t',lineterminator='\n');writer.writeheader()
  for cell in cells:
   stop=False
   for row,tris in probe(proc,cell):
    writer.writerow(row);counts[row['verdict']]+=1
    if table=='replay' and tris:(P/(row['id']+'-'+row['route']+'.json')).write_text(tris)
    if max(cell[2])<100000 and cell[3]>=D('.05') and row['verdict'] not in ['failed with a sentence','right to a step']:
     print('STOP',row,flush=True)
     if tris:(P/('stop-'+row['route']+'.json')).write_text(tris)
     stop=True
   if stop:break
 print(table,counts,flush=True)
if __name__=='__main__':
 with subprocess.Popen([P/'target/release/shell_measure'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as proc:
  for table in sys.argv[1:]:run(table,{'class':classes,'replay':replay}[table](),proc)
  proc.stdin.close()
  assert proc.wait()==0
