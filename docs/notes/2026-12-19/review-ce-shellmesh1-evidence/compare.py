import json,math,collections,ast,re
def normalized(line):
 r=line.rstrip().split('\t')
 if r[0]!='row':return r
 if len(r)!=14:return r
 faces=[]
 for face in json.loads(r[13]):
  n,rest=face.split('@');p,a=rest.split('/')
  if n=='None':faces.append((n,0,float(a)));continue
  normal=ast.literal_eval(n[5:-1]);v=ast.literal_eval(p)
  faces.append((n,round(sum(i*j for i,j in zip(normal,v))*1e-6,4),float(a)))
 return r[:13]+[sorted(faces)]
a=open('main.files').readlines()
b=open('head.files').readlines()
print(len(a),len(b))
print(collections.Counter(x.split('\t')[0] for x in a))
for x,y in zip(a,b):
 p,q=normalized(x),normalized(y)
 if p!=q:print(p[1],p[4],len(p[-1]),len(q[-1]),set(p[-1])-set(q[-1]),set(q[-1])-set(p[-1]))
for who in ['main','head']:
 rows=[l.split('\t') for l in open(who+'.sides')]
 for id in ['plate','tube','corner','bands2','rotated','L2','U2','hole2','neck1','neck2']:
  pairs=[r for r in rows if r[0]==id]
  for r in pairs:
   assert r[6]=='0' and abs(float(r[7])-float(r[3]))<1e-7 and abs(float(r[8])-float(r[4]))<1e-7,r
  assert all(abs(float(pairs[0][i])-float(pairs[1][i]))<1e-7 for i in [3,4]),pairs
 print(who,'10 preview/final pairs pass')
