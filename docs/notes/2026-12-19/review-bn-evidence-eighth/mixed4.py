from confirm4 import *
def mix(w,held,f,allkeys):
 fixed(w)
 where=next(n for n in w.nodes() if n['path'].endswith('.sketch_size'))
 if f=='size':w.hit(where)
 w.enter('44',f,None);w.rc('key','c=ReturnKey')
 if not held:stable(w);readextra(w,'received')
 for i,t in enumerate(['40','12']):
  w.hit(where,fast=True)
  if allkeys:w.rc('key','c=KeyA','logo=1')
  for c in t:w.rc('key','c=Key'+c)
  w.state('sent'+str(i+2));w.rc('key','c=Tab')
  if not held:stable(w);readextra(w,'received'+str(i+2))
 readextra(w,'early');stable(w);readextra(w,'after');w.save()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='mix':
   for field in ['size','value']:
    for j in range(4):
     for h in [True,False]:probe(('early' if h else 'late')+'-'+field+str(j),heavy(200),mix,h,field,True)
  if mode=='mouse':
   for held in [True,False]:
    for op in ['wheel','pan','orbit','right']:
     probe(('early' if held else 'late')+'-'+op,heavy(200),play,held,'value',op)
