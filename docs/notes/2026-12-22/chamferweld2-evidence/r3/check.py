from read import *
import math,ast
def full(file):
 d=data(file)
 for l in (Path(os.environ['W'])/(file+'.out')).read_text().splitlines():
  if 'ROW\t' in l:
   k,*r=l[l.index('ROW\t'):].split('\t')[1:]
   if r[0]!='failed':
    s=float(r[3])
    r=r[:10]+[str(10**math.ceil(math.log10(max(1.e-3,2*s)))),r[10],r[13]]
   d[k]=(r,[])
 return {k:r for k,(r,g) in d.items()}
if __name__=='__main__':
 a=full('reference');b=full(sys.argv[1])
 print(len(a),len(b))
 changes=collections.Counter();examples={}
 for k,v in b.items():
  if k not in a: print('missing',k);continue
  r=a[k]
  if v==r:continue
  if r[0]!=v[0] or v[0]=='failed':print('route',k);continue
  def msg(why):
   changes[why]+=1
   if why not in examples:examples[why]=(k,)
  outside='0.001 ' in k or '0.0001 ' in k
  if k.endswith(('open','built')) and len(k.split())<5 and outside:msg('outside '+k.split()[0]+' '+v[0])
  if v[11]=='false':msg('miss '+k.split()[0])
  if r[11]=='true':
   for i in [3,6,9]:
    if float(r[i])<float(v[i]):
     if float(r[i])<.0005<=float(v[i]) or math.ceil(math.log10(max(.001,2.*float(r[i]))))<math.ceil(math.log10(max(.001,2.*float(v[i])))):msg('step '+str(i)+' '+k.split()[0])
     msg('rise '+str(i)+' '+v[0])
  if any(r[i]!=v[i] for i in [2,5,8]):msg('raw')
 for m,c in changes.items():print(m,c,examples[m])
