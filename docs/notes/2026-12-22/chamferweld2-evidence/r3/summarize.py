from price import *
afile=sys.argv[1]
a=full('reference');b=full(afile)
ds=reviewed()
def item(k):
 if len(k.split())>4:return 'old'
 if k.startswith('rim'):return 'rim'
 key=k[:-4]+'built' if k.endswith('open') else k
 if key in ds:return ds[key][0]
 return 'expanded'
def desc(k):return item(k)=='old' and not k.endswith(('open','new'))
def outside(k):
 if item(k)=='old':
  fields=k.split()
  return abs(float(fields[-2])-float(fields[-3]))>5.0000001e-5
 return abs(float(k.split()[-2]))>5.0000001e-5 and not (k.startswith('notch0_30 ') and k.split()[-2]=='0.0001')
def stats():
 print(len(a),len(b))
 for name in ['old','item2','item5','rim','expanded','all']:
  keys=[k for k in b if (name=='all' or item(k)==name) and not k.endswith('open')]
  print(name,len(keys),collections.Counter(b[k][0] for k in keys),sum(a[k][0]!='failed' and a[k][11]=='false' for k in keys),'red',sum(b[k][0]!='failed' and b[k][11]=='false' for k in keys))
 print('raw',sum(r[0]!='failed' and any(a[k][i]!=r[i] for i in (2,5,8,12)) for k,r in b.items()),'outside',sum(outside(k) for k in b),sum(outside(k) and a[k]!=r for k,r in b.items()))
 print('changed',sum(a[k]!=r for k,r in b.items()),'reopen',sum(k.endswith('open') for k in b),'disagree',sum(k.endswith('open') and b[k[:-4]+('new' if item(k)=='old' else 'built')]!=r for k,r in b.items() if not k.endswith('open') or k[:-4]+('new' if item(k)=='old' else 'built') in b))
 for prop in range(3):
  out=[(price(r)[prop],k) for k,r in b.items() if r[0]!='failed' and not k.endswith('open') and price(r)[prop]]
  print('minmax',prop,min(out),max(out),'exact',max(x for x in out if b[x[1]][0]=='exact'))
  print('exact changed', max(x for x in out if b[x[1]][0]=='exact' and a[x[1]]!=b[x[1]]))
if __name__=='__main__':stats()
