from probes3 import *
import sweep as sw
def typedkey(w,c,pad=False,fast=False):
 key={' ':'Space','(':'Key9',')':'Key0','-':'Minus','+':'Equals','.':'Period',',':'Comma','/':'Slash'}.get(c,'Key'+c.upper())
 if pad:key={'-':'NumpadSubtract','.':'NumpadDecimal'}.get(c,'Numpad'+c)
 args=['key','c='+key,'t='+c]
 if c in '()+A':args+=['shift=1']
 if not fast:args+=['wait=1']
 result=w.rc(*args)
 if '"ok":1' not in result:print('REJECTED',args,result);return False
 return True
def label(w,wk):
 if wk:start(w)
 else:w.line()
 w.press('Pick');w.click(784,369) if wk else w.at(25,20);w.press('Dimension');w.state('placed')
 w.click(784,381) if wk else w.at(25,17.3)
 w.state('canvas')
def apply_exit(w,a):
 if a=='click':w.click(950,354)
 elif a=='Save':w.save('first')
 elif a=='pad':print(w.key('NumpadEnter'))
 else:w.key(a)
 idle(w);w.state('answer');w.save()
def starters(w,wk,t,a,pad=False):
 label(w,wk)
 for i,c in enumerate(t):
  if not typedkey(w,c,pad):w.save();return
  w.state('key'+str(i))
 apply_exit(w,a)
def toolbar(w,wk,act,pre):
 if pre=='blank':label(w,wk)
 else:
  prepare(w,wk)
  if pre=='typed':w.enter('14','value',None)
  if pre=='same':w.enter('10','value',None);w.press('Fit')
  if pre=='draft':
   w.enter('14','value',None);w.state('input')
 if act in ['Q','A','F','W','E','ShiftA','Qesc']:
  typedkey(w,'A' if act=='ShiftA' else act[0].lower())
  if act=='Qesc':w.key('Escape')
 else:w.press(act)
 idle(w);w.state('tool');typedkey(w,'3');s=w.state('digit')
 if s['value'] is not None or s['size']:w.key('ReturnKey')
 idle(w);w.state('end');w.save()
def curves(w,k):
 w.press('Sketch Top');sw.draw(w,k);sw.place(w,k,'P');w.state('placed')
 w.at(*sw.spec[k][1]);a=w.state('label')
 if a['value'] is None:
  w.at(*sw.spec[k][1],dbl=True);w.state('reopen');w.press('Fit');w.state('fit')
 typedkey(w,'-');w.state('minus');typedkey(w,'3');w.state('three');apply_exit(w,'ReturnKey')
def ref(w,c):
 sw.setup(w,'face','ref','T');w.state('reference')
 if c=='enter':w.key('ReturnKey')
 else:typedkey(w,c)
 w.state('key');w.save()
def arc(w):
 w.line();w.place();w.enter('12');w.press('Line');w.at(-30,10);w.at(-20,10)
 w.state('began');typedkey(w,'a');w.state('arc');w.at(-12,18);w.state('next');w.key('Escape');w.save()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='start':
   for wk in [False,True]:
    for t in ['(2+1)',',5','+3',' 7','.5','--3','-3']:
     for a in ['ReturnKey','Tab','click']:
      probe('start-'+str(wk)+t.replace(' ','space')+a,big() if wk else None,starters,wk,t,a)
    for t in ['-3','.3']:probe('pad-'+str(wk)+t,big() if wk else None,starters,wk,t,'pad',True)
  if mode in ['tool','quick']:
   for wk in ([False,True] if mode=='tool' else [False]):
    for pre in (['blank','typed','same','focused'] if mode=='tool' else ['blank']):
     for act in ['Q','Pick','Select','Qesc','W','Move','E','Rotate','A','ShiftA','F','Fit']:
      probe('tool-'+str(wk)+pre+act,big() if wk else None,toolbar,wk,act,pre)
  if mode=='other':
   for k in ['angle','circle']:probe('neg'+k,None,curves,k)
   for c in ['-','3','.','enter']:probe('ref'+c,sw.stock('face','ref'),ref,c)
   probe('arc',None,arc)
