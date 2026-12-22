from analyze import *
for t in sys.argv[1:]:
 for group in ('band','width'):
  if not (S/f'{t}-{group}.out').exists():continue
  parts=collections.Counter()
  for row in parse(t+'-'+group):
   key,w,r,h,v,e,raw,read,u,msg,f,ne,nv,um,tol=row
   if float(h)<0 or key.startswith('stock'):continue
   if group=='band' and float(key.split()[-1])>float(w):continue
   parts[r,um, 'bad' if r!='failed' and abs(float(v)-float(h))>float(e) else '-']+=1
   if key.startswith('90 0 200 20 1.5 ') and float(key.split()[-1])>=1.499 and float(key.split()[-1])<=1.5 and key.split()[-1] in ['1.49995','1.49999','1.49997','1.499999','1.499999999','1.5']:
    print(key,r,f,um,v,msg[:86])
  print(t,group,parts)
