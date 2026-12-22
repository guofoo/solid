import itertools
places=[0,100000,1000000,3500000,3582578.5,3582579,10000000,17000000,20000000,50000000,100000000]
def lines():
 for k,o,t in [('post','lo',2),('small','hi',1),('big','hi',8),('L','side',2),('lip','lo',1),('turn','hi',2),('box','hi',2),('hole','hi',2)]:
  for p in places:
   for x,y in [(p,0),(0,p),(p,p),(-p,0),(0,-p),(-p,-p)]:
    yield k,o,t,x,y
 for k in ['box','L','hole','turn','lip','post','small','big']:
  for t in [0.5,2,8]:
   if k=='small' and t==8 or k=='lip' and t>=2:continue
   for o in ['lo','hi','both']+(['side'] if k in ['L','box'] else []):
    for x in [0,10000000]:
     yield k,o,t,x,0
 for x in [0,10000000]:
  yield 'lip','both',1,x,0
  yield 'lip','hi',1,x,0
  yield 'small','both',1,x,0
if __name__=='__main__':
 for r in dict.fromkeys(lines()):print(*r,sep='\t')
