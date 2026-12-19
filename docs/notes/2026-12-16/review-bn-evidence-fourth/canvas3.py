from thirdread import *
names={'a':'KeyA','b':'KeyB','c':'KeyC','-':'Minus','3':'Key3','4':'Key4','0':'Key0','1':'Key1','2':'Key2','(':'Key9',')':'Key0','.':'Period'}
def omitted(w,wk,pre,t,by):
 if wk:start(w)
 else:w.line()
 w.press('Pick')
 if wk:w.click(784,369)
 else:w.at(25,20)
 if pre in ['10','18']:
  w.size();w.enter(pre,'size',None)
 w.press('Dimension');w.state('placed')
 if pre=='fit':w.press('Fit')
 elif pre not in ['field','size']:
  if wk:w.click(784,381)
  else:w.at(25,17.3)
 elif pre=='size':w.size()
 w.state('at')
 for i,c in enumerate(t):
  assert '"ok":1' in w.rc('key','c='+names[c],'t='+c,'wait=1')
  w.state('key'+str(i))
 w.grab('typed')
 if by=='click':w.click(950,354)
 if by=='cmd':savekey(w)
 if by=='save':w.save('first')
 if by in ['Tab','ReturnKey']:w.key(by)
 if by=='close':
  w.rc('close')
  ns=until(w.nodes,lambda ns:any(n['path'].endswith('.close_cancel') and n['bounds'][2]>0 for n in ns),'Cancel on close')
  w.hit(next(n for n in ns if n['path'].endswith('.close_cancel')))
 idle(w);w.state('after');w.save()
if __name__=='__main__':
 for wk in [False,True]:
  for t in sys.argv[1:]:
   for p in os.environ.get('FOCUS','label field size fit 10 18').split():
    for by in (['ReturnKey','Tab','click','cmd','save','close'] if p=='label' and 'SHORT' not in os.environ else ['ReturnKey']):
     probe('canvas-'+str(wk)+'-'+p+'-'+t+'-'+by,big() if wk else None,omitted,wk,p,t,by)
