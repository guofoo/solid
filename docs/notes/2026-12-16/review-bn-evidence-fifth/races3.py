from thirdread import *
def flight(w,f,act):
 prepare(w,True)
 if f=='size':w.size()
 if act in ['Line','Save','Undo']:node=w.button(act)
 w.enter('0',f,None)
 w.rc('key','c=ReturnKey')
 if act=='space':w.click(950,354,fast=True)
 elif act=='digit':w.text('9',True)
 elif act=='esc':w.rc('key','c=Escape')
 elif act=='circle':w.click(435,417,fast=True)
 elif act=='cmd':w.rc('key','c=KeyS','logo=1')
 else:w.hit(node,fast=True)
 w.state('early')
 idle(w)
 if act in ['Save','cmd']:
  until(w.bar,lambda s:'Saved' in s,'the queued Save');snap(w,'first')
 w.state('after');w.save()
def second(w,mode):
 w.line();w.press('Circle');w.at(-30,-30);w.at(-20,-30)
 w.press('Dimension');w.at(25,20);w.size();w.enter('18','size',None)
 w.at(25,12,fast=mode.startswith('burst'))
 if not mode.startswith('burst'):w.state('draft')
 if 'digit' in mode:w.text('7',True);w.state('replaced')
 else:w.at(-30,-20)
 w.state('second');w.save()
def other(w,k,r):
 import sweep as sw
 face='face' if k.startswith('ref') else 'plain'
 sw.prepare(w,face,k)
 if face=='face':sw.ready(w)
 sw.draw(w,k)
 if face=='face':sw.ready(w)
 if r=='T':w.press('Dimension')
 picks=sw.spec[k][0]
 if r=='P':
  for i,p in enumerate(picks):w.at(*p,shift=i>0)
 t='40' if k=='across' else '18'
 w.size();w.enter(t,'size',None)
 if r=='P':w.press('Dimension')
 else:
  for p in picks:w.at(*p)
  if k=='ref':w.at(25,50)
  if k=='across':w.at(42,17)
 w.state('opened');w.grab('opened')
 if face=='plain':w.key('ReturnKey');idle(w);w.state('answer')
 w.save()
def relabel(w,f,dbl):
 w.press('Sketch Top')
 for a,b in [(-30,-30),(35,35)]:
  w.press('Circle');w.at(a,b);w.at(a+10,b)
 w.press('Dimension')
 for a,b in [(-30,-30),(35,35)]:
  w.at(a,b+10);w.enter('24')
 w.press('Pick');w.at(-55,50)
 if f=='draft':w.size();w.enter('27','size',None)
 w.at(-19.48,-19.48,dbl=True);w.state('one')
 if f=='size':w.size()
 if f!='draft':w.enter('0',f)
 w.click(799,300,dbl=dbl);w.state('two')
 w.text('9');s=w.state('nine')
 if s['focus']=='Value' and s['value']=='9':w.key('ReturnKey');w.state('answer')
 w.save()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='flight':
   for f in ['value','size']:
    for a in ['digit','circle','Line','space','esc','Save','Undo','cmd']:probe('flight-'+f+'-'+a,grow(320),flight,f,a)
  if mode=='draft':
   for a in ['normal','burst','burstdigit']:probe(a+'second',None,second,a)
   import sweep as sw
   for k in ['circle','angle','across','ref','refround']:
    for r in ['T','P']:
     if k=='across' and r=='P':continue
     probe(k+r,sw.stock('face',k) if k.startswith('ref') else None,other,k,r)
   for f in ['value','size','draft']:
    for dbl in [True,False]:probe('relabel-'+f+str(dbl),None,relabel,f,dbl)
