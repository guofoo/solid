from beyond import *
def motion(w,p,q,move=True):
 start,end=p,q
 def send(k,pos):
  x,y=pos;w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'wait=1')
 send('down',start)
 if move:
  send('move',((p[0]+q[0])/2,(p[1]+q[1])/2))
  send('move',end)
 send('up',end)
def drag(w,mode):
 if mode in ['point','line']:
  w.line();w.press('Pick');w.key('Escape')
  p=(749 if mode=='point' else 732,384);q=(p[0]+40,340)
 else:
  w.press('Sketch Top');w.press('Circle');w.at(-30,-30);w.at(-20,-30)
  w.press('Dimension');w.at(-30,-20);w.enter('24')
  w.press('Pick');w.at(55,50)
  p=(586,514);q=(649,462) if mode!='near' else (587,515)
 w.grab('before')
 if mode=='double':w.click(*p,dbl=True)
 else:motion(w,p,q,mode!='release')
 s=w.state('release')
 if mode=='double' and s['focus']=='Value':w.enter('28')
 w.grab('after');w.save()
 w.grab('stored')
def noask(w,mode):
 w.line()
 w.press('Line');w.at(-40,-20);w.rc('mouse','k=move','x=598','y=516','wait=1')
 w.size();w.enter('25','size',None)
 if mode=='Save':w.save('during')
 elif mode=='Cmd':savekey(w)
 elif mode=='Click':w.at(-25,-20)
 elif mode=='Button':w.press('Fit')
 s=w.state('after')
 if mode!='Click':
  w.size();s=w.state('size')
  if s['size']=='25':w.key('ReturnKey');w.state('answer')
 w.key('Escape');w.state('kept');w.save()
def go(pre):
 for m in ['label','release','near','point','line','double','Save','Cmd','Click','Button']:
  try:
   with session(pre+'-'+m) as w:
    if m[0].isupper():noask(w,m)
    else:drag(w,m)
  except Exception:traceback.print_exc()
if __name__=='__main__':go(sys.argv[1])
