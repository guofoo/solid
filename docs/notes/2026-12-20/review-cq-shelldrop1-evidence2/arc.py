import csv,math,sys,os
from pathlib import Path
from collections import Counter
D=Path(os.environ['D'])
def table(name,rows):
 with (D/(name+'.tsv')).open('w') as f:
  csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
def rows(name):
 return [s.split(" ... ")[-1].strip().split('\t') for s in (D/(name+'.log')).read_text().splitlines()]
def hand(w,h,d,t,s,n):
 # Simpson quadrature of the two height fields, with rationalized drop from the crown
 r=(w*w/4+s*s)/(2*abs(s))
 sign=math.copysign(1,s)
 def area(x0,x1,offset):
  a=r-sign*offset
  def y(x):
   u=(x-w/2)**2
   return h+s-2*offset-sign*u/(a+math.sqrt(a*a-u))
  dx=(x1-x0)/2048
  return dx/3*math.fsum((1 if i in (0,2048) else 4 if i%2 else 2)*y(x0+i*dx) for i in range(2049))
 return d*area(0,w,0)-(d-(n==1)*t)*area(t,w-(n!=3)*t,t)
def collect(name):
 result={}; faces={}; no=set()
 for row in rows(name):
  if row[0]=='CELL':key=float(row[1]),float(row[2]),int(row[3])
  elif row[0]=='UNREAD':no.add(key)
  elif row[0]=='FALL':fid,kind,read=row[1:]
  elif row[0]=='MAX':
   role='inner' if float(row[2]) else 'outer'
   faces[key+(fid,role)]=(kind,int(row[3]),float(row[4]),float(row[5]))
  elif row[0]=='BUILD':
   w,h,d,t,s,n=map(float,row[1:7])
   val=hand(w,h,d,t,s,n)
   result[key]=(row[7],float(row[8]),float(row[9]),float(row[10]),val,float(row[8])-val,(float(row[9])-val)/float(row[10]),float(row[11]),h+s-t,float(row[11])-(h+s-t),"-",*row[12:])
 table(name,[['width','sag','open','exact','volume','shown','step','hand','delta','shown_steps_off','mesh_y','hand_y','mesh_miss','unreadable','text','reason']]+[k+v for k,v in result.items()])
 table(name+'_faces',[['width','sag','open','fid','role','surface','samples','dist','angle']]+[k+v for k,v in faces.items()])
 print(name,len(result),len(faces),Counter((v[0],v[10]) for v in result.values()))
 for k,v in result.items():
  if False and k[:2]==(40.,.001) or False and v[0]=='true' and abs(v[6])>1:print(k,v)
 return result,faces
def read(p):
 with p.open() as f:return list(csv.reader(f,delimiter='\t'))[1:]
def check(name):
 vals,fs=collect(name)
 old='trial_matrix' if name in ('margins','fresh','main_matrix') else 'extra'
 for x in ['true','false']:
  vs=[v for v in vals.values() if v[0]==x]
  print(name,x,len(vs),'over half',sum(abs(v[6])>.50000001 for v in vs),'over step',sum(abs(v[6])>1.00000001 for v in vs),'max',max(abs(v[6]) for v in vs))
 prior={(float(r[0]),float(r[1]),int(r[2])):r[3] for r in read(D.parent/(old+'.tsv'))}
 lost=[k for k in vals if prior[k]=='true' and vals[k][0]=='false']
 print('lost',len(lost),lost[:24],'gained',sum(prior[k]=='false' and vals[k][0]=='true' for k in vals))
 table(name+'_lost',[['width','sag','open']]+lost)
 if fs:
  prev={tuple(r[:5]):r[5:] for r in read(D.parent/(old+'_faces.tsv'))}
  now={tuple(r[:5]):r[5:] for r in read(D/(name+'_faces.tsv'))}
  print('margin differences',len(set(prev)-set(now)),len(set(now)-set(prev)),sum(prev[k]!=now[k] for k in prev.keys()&now.keys()))
  print('max',max(v[-2] for v in fs.values()),max(v[-1] for v in fs.values()))
for n in sys.argv[1:]:check(n)
