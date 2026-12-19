import sys, math,collections,csv,re
from decimal import Decimal as Q
from pathlib import Path
meta={r['case']:r for r in csv.DictReader(open('engineer-stage2_direct.tsv'),delimiter='\t') if r['mode']=='triangle'}
for task in sys.argv[1:]:
 for who in ['main','head']:
  counts=collections.Counter()
  with open(who+'.'+task+'.tsv','w') as out:
   print('case route scan mechanism handV handA gotV gotA openEdges wall0 wall1 wall2 wall3 wall4 wall5 maxDepthMiss status shownV stepV shownA stepA'.replace(' ','\t'),file=out)
   for line in open(who+'.'+task):
    r=line.rstrip('\n').split('\t')
    id,route=r[:2]
    if task=='sides' and not id.startswith('large'): continue
    if id.startswith('large'):k,t=Q(5000000),Q(id[5:]); tag='box_3'
    else:
     tag,k,t=re.split('K|T',id);k,t=Q(k),Q(t)
    opens=([int(i) for i in tag[4:]] if tag.startswith('mask') else [2,3]+([1] if tag.endswith('3') else []))
    m=meta.get(id,{})
    b=[20*k,24*k,12*k];c=[0,0 if tag.startswith('box') else 12*k,0]
    closed=[sum(2*i+j not in opens for j in range(2)) for i in range(3)]
    inner=[s-t*n for s,n in zip(b,closed)]
    vol=math.prod(b)-math.prod(inner)
    area=sum(2*math.prod(b)/s+(2*closed[i]-2)*math.prod(inner)/inner[i] for i,s in enumerate(b))
    first=[id,route,m.get('scan',''),m.get('mechanism',''),vol,area]
    if r[2]=='ERR':
     counts[route,'refuse']+=1; print(*first,r[3],sep='\t',file=out);continue
    eps=max(1e-9,16*math.ulp(float(max(b))));vs=[[] for i in range(6)];err=[];patches=[0.]*12;miss=0
    for tri in r[9].split('|'):
     axis,x,y,z,a=tri.split(','); f=int(axis);i=f//2
     choices=[]
     for face,depth in [(f,0),(f^1,float(t))]:
      if depth and face in opens:continue
      sign=1 if face%2 else -1
      ds=[float(b[i])/2-sign*(float(q)-float(c[i])) for q in [x,y,z]]
      choices.append((max(abs(v-depth) for v in ds),face,depth,ds))
     e,face,depth,ds=min(choices);miss=max(miss,e)
     if depth:vs[face].extend(ds)
     patches[face+(6 if depth else 0)]+=float(a)
    for f in range(6):
     i=f//2; outer=math.prod(b)/b[i]; inside=math.prod(inner)/inner[i]
     for got,want in [(patches[f],outer-inside if f in opens else outer),(patches[6+f],0 if f in opens else inside)]:
      if abs(got-float(want))>16*eps*float(max(b)):err.append('surface'+str(f))
    if miss>eps:err.append('walls')
    if int(r[6]):err.append('edges')
    if abs(float(r[3])-float(vol))>eps*float(area):err.append('V')
    if abs(float(r[4])-float(area))>16*eps*float(max(b)):err.append('A')
    if len(r)>10:
     for got,want,step in [(r[10],vol,r[11]),(r[12],area,r[13])]:
      if abs(Q(got)-want)>Q(step):err.append('digits')
    status=','.join(sorted(set(err))) or 'ok'
    counts[route,'wrong' if err else 'ok']+=1
    print(*first,r[3],r[4],r[6],*['%0.15g:%0.15g'%(min(q),max(q)) if q else '-' for q in vs],miss,status,*r[10:],sep='\t',file=out)
  print(who,task,counts)
