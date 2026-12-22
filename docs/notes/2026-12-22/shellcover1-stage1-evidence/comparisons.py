from analyse import *
def diff(before,after,label):
 stats(after,label)
 assert set(before)==set(after)
 def state(r):return r[0] if blocked(r)=='-' else ('exact' if r[0]=='exact' else blocked(r))
 c=collections.Counter()
 out=collections.Counter()
 for key,r in before.items():
  s=after[key]
  a,b=state(r),state(s)
  c[a,b]+=1
  if a!=b:out[key[0],a,b]+=1
 print(c)
 print(out)
def join():
 raw=load('primary','rest','fineCentred')
 re=load('rerun')
 for k,v in re.items():
  assert raw[k][0]=='doc' or v[0]==raw[k][0] and v[1:9]==raw[k][1:9],(k,v,raw[k])
  raw[k]=v
 return raw
if __name__=='__main__':
 before=join()
 assert len(before)==620
 stats(before,'base')
 for file in ['local','guard']:
  if Path(file+'.log').exists():diff(before,load(file),file)
 if Path('bounds.log').exists():
  bb={}
  for line in Path('bounds.log').read_text().splitlines():
   r=line.split('\t')
   if len(r)>=6:bb[tuple(r[:5])]=r[5:]
   if line.startswith('BRACKET'):print(line)
  stats(bb,'brackets')
