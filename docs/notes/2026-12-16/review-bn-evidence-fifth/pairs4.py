from keys4 import *
def readextra(w,stage):
 a=w.state(stage)
 ns=w.nodes()
 extra=[(n['path'].split('.')[-1],n.get('value'),n['bounds'], 'focused' in n['states']) for n in ns if ('focused' in n['states'] or (n.get('value') and n['bounds'][2]>0 and n['role']!='button'))]
 print(json.dumps([stage,extra]),file=(w.root/'extra').open('a'))
 return a
def pos(n,off=None):
 x,y,a,b=n['bounds'];return (round(x+(a/2 if off is None else off),2),round(y+b/2,2))
def play(w,held,f,mode,old='12',target='size',width=None):
 fixed(w)
 if width:
  w.rc('resize','w='+str(width),'h=760')
  until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'wrapped layout')
  w.grab('before')
 ns=w.nodes()
 size=next(n for n in ns if n['path'].endswith('.sketch_size'))
 value=valueNode(w)
 if f=='size':w.hit(size)
 btn=None
 if mode in ['Undo','Redo','Finish Sketch','Line','Circle','Trim','Fit','Pick','Sketch 1','UndoRedo','Save','FitDelete']:
  btn=w.button({'UndoRedo':'Undo','FitDelete':'Fit'}.get(mode,mode))
  if mode=='UndoRedo':redo=w.button('Redo')
 if mode.startswith('Name'):btn=next(n for n in ns if n['path'].endswith('.name_row.name'))
 if mode=='props':btn=next(n for n in ns if n['role']=='button' and 'Vertical:' in n['name'])
 if mode.startswith('field'):
  where={'size':size,'value':value}[target]
  off=5 if 'left' in mode else 14 if 'mid' in mode else None
  coord=pos(where,off)
 if mode.startswith('Said'):
  suffix=mode[4:]
  if suffix in ['Fit','Line','Sketch 1','Pick']:btn=w.button(suffix)
 w.enter(old,f,None)
 if mode.startswith('Said'):
  if btn:w.hit(btn,fast=True)
  elif suffix=='circle':w.click(435,417,fast=True)
  elif suffix=='empty':w.click(950,354,fast=True)
 else:
  w.rc('key','c=ReturnKey')
  if not held:idle(w);readextra(w,'received')
  def key(k,*args):w.rc('key','c='+k,*args,*([] if held else ['wait=1']))
  def click(x,y,**kwargs):w.click(x,y,fast=held,**kwargs)
  def digits(t):
   for c in t:w.text(c,held)
  def gesture(k,x,y,b=0,*args):w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'b='+str(b),*args,*([] if held else ['wait=1']))
  if mode.startswith('field'):
   click(*coord)
   if not held:readextra(w,'caret')
   if 'all' in mode:key('KeyA','logo=1')
   if 'bk' in mode:key('Backspace')
   if 'none' not in mode:digits('40')
   if 'circle' in mode:click(435,417)
   if 'empty' in mode:click(950,354)
  elif btn:
   w.hit(btn,fast=held)
   if mode=='UndoRedo':w.hit(redo,fast=held)
   if mode=='FitDelete':key('Delete')
   if mode=='NameText':key('KeyA','logo=1');digits('47')
  elif mode.startswith('Tab') or mode.startswith('Shift'):
   key('Tab',*(['shift=1'] if mode.startswith('Shift') else []))
   if 'twice' in mode:key('Tab','shift=1')
   if 'type' in mode:digits('40')
  elif mode=='Esc':key('Escape')
  elif mode=='Delete':key('Delete')
  elif mode=='blank':click(950,354)
  elif mode=='edge':click(110,749)
  elif mode=='corner':click(37,113)
  elif mode=='wheel':gesture('scroll',950,354,0,'dy=40')
  elif mode in ['right','pan','orbit','point']:
   if mode=='right':gesture('click',950,354,1)
   else:
    x,y,b=(757,278,0) if mode=='point' else (950,354,2)
    flags=['shift=1'] if mode=='pan' else []
    gesture('down',x,y,b,*flags);gesture('move',x+17,y+12,b,*flags);gesture('move',x+40,y+20,b,*flags);gesture('up',x+40,y+20,b,*flags)
  elif mode=='digit':digits('40')
  else:raise Exception(mode)
 a=readextra(w,'early');idle(w)
 if mode=='Save':until(w.bar,lambda s:'Saved' in s,'deferred save');snap(w,'first')
 if mode=='right':
  readextra(w,'context');w.grab('menu')
  if any(n['role']=='menu_item' and n['bounds'][2]>0 for n in w.nodes()):w.key('Escape')
 readextra(w,'after')
 if width or mode in ['NameText','wheel','orbit','pan','point','props','fieldnone','fieldmid','fieldleft','edge']:w.grab('after')
 if width:
  w.rc('resize','w=1320','h=820')
  until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'restored layout')
 w.save()
def both(mode,f='size',old='12',dest='size',width=None,n=200):
 for held in [False,True]:
  tag='-'.join(['wait' if held else 'done',str(n),f,old,dest,mode.replace(' ',''),str(width or 1320)])
  probe(tag,heavy(n),play,held,f,mode,old,dest,width)
if __name__=='__main__':
 for group in sys.argv[1:]:
  if group=='cursor':
   for f in ['size','value']:
    for dest in ['size','value']:
     for mode in ['field','fieldnone','fieldleft','fieldmid','fieldcircle','fieldallcircle']:both(mode,f,'12',dest)
  if group=='misc':
   for mode in ['Undo','UndoRedo','Delete','Finish Sketch','Line','Circle','Trim','Fit','Pick','Sketch 1','Save','FitDelete','Name','NameText','props','Tab','Shift','Shifttype','Shifttwicetype','Tabtype','Esc','blank','edge','corner','wheel','right','pan','orbit','point','digit']:
    both(mode)
  if group=='width':
   for width in [483,760]:
    for mode in ['Fit','FitDelete','Pick','Line','Finish Sketch','Save']:both(mode,width=width)
  if group=='said':
   for f in ['size','value']:
    for mode in ['Fit','Line','Sketch 1','Pick','empty','circle']:probe('said-'+f+'-'+mode.replace(' ',''),heavy(200),play,True,f,'Said'+mode)
