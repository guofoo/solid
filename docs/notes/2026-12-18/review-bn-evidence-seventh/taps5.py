from extra4 import *
def mouse(w,kind,xy,when=None,b=0,wait=False,more=()):
 args=['mouse','k='+kind,'x='+str(xy[0]),'y='+str(xy[1]),'b='+str(b)]
 if when!=None:args+=['time='+str(when)]
 if wait:args+=['wait=1']
 r=w.rc(*args,*more)
 assert '"ok":1' in r,(args,more,r)
def where(w,f):
 if f=='size':return next(n for n in w.nodes() if n['path'].endswith('.sketch_size'))
 return valueNode(w)
def named(w,stage):return w.state(stage)
def nums(w,t):
 for c in t:w.rc('key','c=Key'+c)
def full(w):
 stable(w)
 w.state('after')
 w.save()
 w.press('Line');w.state('next')
def taps(w,f,held,gap,count,stage,t):
 fixed(w)
 p=pos(where(w,f))
 mouse(w,'click',p,100. if gap else None,wait=True)
 w.key('KeyA','logo=1')
 w.enter('12',f,None)
 w.rc('key','c=ReturnKey')
 if not held:
  idle(w);w.state('refused')
 for i in range(count):
  mouse(w,'click',p,100.+gap+0.09*i if gap else None)
 if stage=='read':
  w.state('early');stable(w)
  w.state('caret')
 nums(w,t);w.state('keys')
 full(w)
def labeltaps(w,held,count,repeat):
 start(w);w.press('Pick')
 mouse(w,'dblclick',(704,377),90.,wait=True)
 a=w.state('opened')
 if a['focus']!='Value':w.save();return
 w.enter('12','value',None)
 w.rc('key','c=ReturnKey')
 if not held:stable(w);w.state('refused')
 for i in range(count):mouse(w,'click',(704,377) if repeat else (571,335),92.+.1*i)
 nums(w,'35');w.state('keys');full(w)
def cases():
 for mode in sys.argv[1:]:
  if mode in ['short','fast','counts','free']:
   for f in ['size','value']:
    for gap,count,n in ([(.1,1,200),(2,1,200)] if mode in ['short','fast'] else [(2,2,200),(2,3,200),(.1,2,200),(.1,3,200)] if mode=='counts' else [(0,1,64),(0,1,100),(0,1,200)]):
     for held in [False,True]:
      tag=f'{mode}-{f}-{gap}-{count}-{n}-'+('wait' if held else 'done')
      probe(tag,heavy(n),taps,f,held,gap,count,'fast' if mode=='fast' else 'read','40')
  if mode=='label':
   for count in [1,2,3]:
    for repeat in [True,False]:
     for h in [False,True]:
      probe(f'label-{count}-{repeat}-{h}',wider(),labeltaps,h,count,repeat)
if __name__=='__main__':cases()
