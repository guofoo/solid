from replay import *
def stats(m):
 ts=tri(m);b=bounds(ts);ctr=[(l+h)*.5 for l,h in zip(b[::2],b[1::2])]
 normals=[cross(sub(y,x),sub(z,x)) for x,y,z in ts]
 return [len(ts),math.fsum(dot(sub(t[0],ctr),u)/6 for t,u in zip(ts,normals)),math.fsum(math.hypot(*u)*.5 for u in normals)]
def steps(path):
 for s in subprocess.check_output(['./intern'],stdin=open(path),text=True).splitlines():
  k,*fields=s.split('\t')
  yield k,list(map(json.loads,fields)) if k!='report' else fields[0]
def detail(n,kind):
 h=hand(n);p='c' if kind=='inner' else 'r'
 path=n+'-'+kind+'.in';index=0
 for k,m in steps(path):
  if k=='report':
   print(m);continue
  if k=='before':index+=1
  if k in ['refA','refB','tool','before']:continue
  q=measure(tri(m),h,p)
  print(index,k,len(m[1]),'V',round(q['vol']-float(h['inner' if p=='c' else 'V']),7),'A',round(q['area']-float(sum(h[p])),7),'err',q['maxerr'],'rev',q['rev'],'overlap',q['overlap'],'gap',q['gap'],'multi',q['multi'])
if __name__=='__main__':
 detail(*sys.argv[1:])
