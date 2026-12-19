from replay import *
f=open('movement.tsv','w');v=open('public.tsv','w')
tsv(f,'name','phase','number','max virtual motion','coordinates','plane tolerance','largest flip dV','flip height','quad')
tsv(v,'name','phase','matches vertices and indices')
for n,d in cases():
 m=d['false']
 for k,op in [('c','inner'),('d','raw')]:
  save('tmp.in',m['stock'],m['tool'],m['inner'] if k=='d' else None)
  a=next(graph('tmp.in',['same']))[1]
  tsv(v,n,k,a is not None and a[:2]==m[op][:2])
  j=0
  for l in subprocess.check_output(['./motions'],stdin=open('tmp.in'),text=True).splitlines():
   mode,*cols=l.split('\t')
   if mode=='shift':row=cols;flip=['0','-','-']
   elif mode=='flip' and abs(float(cols[0]))>abs(float(flip[0])):flip=cols
   elif mode=='out':
    j+=1;tsv(f,n,k,j,*row,*flip)
