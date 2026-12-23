from read import *
a=data('control')
b=data(sys.argv[1])
cnt=collections.Counter()
for key,(v,g) in b.items():
 if key.endswith('open') or key not in a: continue
 r=a[key][0]
 if v[0]!=r[0]:print('route',key);continue
 if r[0]=='failed':continue
 if v[11]=='false': print('miss',key,v[:6])
 if v[3]!=r[3] and r[11]=='true':
  cnt[key.split()[0]]+=1
  if key.endswith(('0.0001 built',' 0 built')) or float(v[10])>float(r[10]):print('coarser',key,r[3],v[3],r[10],v[10])
print(len(b),cnt)
