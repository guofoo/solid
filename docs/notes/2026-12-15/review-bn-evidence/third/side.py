from review import *
def side(w,m):
 w.line()
 if m in ['two','swap','circle','resurrect','repeat']:
  w.press('Line');w.at(20,40);w.at(40,40);w.key('Escape')
  if m=='circle':w.press('Circle');w.at(-30,-30);w.at(-20,-30)
 if m=='drawing':
  w.press('Line');w.at(-20,20);w.rc('mouse','k=move','x=650','y=384','wait=1');w.size();w.enter('25','size');w.save();return
 if m=='relation':
  w.press('Pick');w.at(25,20);w.press('Vertical');w.state('vertical');w.save();return
 w.place()
 w.state('ask')
 if m.startswith('size'):
  w.size();w.enter('12','size',None)
  k=m[4:]
  if k=='save':w.save('during');w.state('after');return
  if k=='click':w.at(-40,40)
  if k=='finish':w.press('Finish Sketch')
  if k=='tab':w.key('Tab')
  if k=='escape':w.key('Escape')
  if k=='cmd':w.key('KeyS','logo=1')
  w.state(k)
 elif m in ['two','swap','circle','repeat']:
  w.enter('12',key=None)
  if m=='circle':w.at(-30,-20,fast=True)
  else:w.at(30,40);w.state('next');w.at(30,55,fast=True)
  w.enter('17',fast=True)
  if m=='swap':
   w.press('Pick');w.at(25,20);w.state('one-click');w.text('3');w.state('digit')
  if m=='repeat':
   w.press('Pick');w.at(25,20,dbl=True);w.enter('14',key=None);w.at(30,40,dbl=True);w.state('double2');w.enter('18')
 elif m=='resurrect':
  w.enter('12',key=None);w.at(30,40);w.press('Pick');w.key('Escape');w.at(25,20);w.state('reselect')
  w.text('3');w.state('digit')
 elif m in ['escape','keep','history','blurhist']:
  w.enter('12',key=None)
  if m=='blurhist':w.at(-40,40)
  elif m=='history':w.key('ReturnKey')
  else:w.key('Escape')
  w.state('response')
  if m=='escape':w.key('Escape');w.state('response2')
  if m!='escape':
   w.save('first')
   for i,k in enumerate(['Undo','Undo','Redo','Redo'] if m!='keep' else ['Undo','Redo']):
    w.press(k);w.state(k);w.save(k+str(i))
   return
 elif m in ['Backspace','Delete','ArrowLeft','KeyZ','resize','Finish Sketch','Circle','Sketch 1','Fit','Roll Back','Top','Pick','click','save','cmdsave','Tab','Undo']:
  w.enter('12',key=None)
  if m in ['Backspace','Delete','ArrowLeft']:
   if m=='Delete':w.key('ArrowLeft')
   w.key(m);w.state('editing')
   if m=='ArrowLeft':w.text('5');w.state('inserted')
   w.key('ReturnKey')
  elif m=='KeyZ':w.key(m,'logo=1')
  elif m=='resize':w.rc('resize','w=990','h=730')
  elif m=='click':w.at(-40,40)
  elif m=='save':w.save('during');w.state('after');return
  elif m=='cmdsave':w.key('KeyS','logo=1')
  elif m=='Tab':w.key('Tab')
  else:w.press(m)
  w.state('action')
 elif m=='empty':
  w.key('Backspace');w.state('empty');w.key('ReturnKey');w.state('action')
 else:w.enter(m)
 w.save()
if __name__=='__main__':
 for i,m in enumerate(sys.argv[1:] or ['sizesave','sizecmd','sizeclick','sizetab','sizeescape','sizefinish','circle','two','swap','repeat','resurrect','12.3456789','0.000000001','-5','12,5','1+2','abc','empty','Backspace','ArrowLeft','Delete','KeyZ','resize','Finish Sketch','Circle','Sketch 1','Fit','Roll Back','Top','Pick','click','save','cmdsave','Tab','Undo','escape','keep','history','blurhist','relation','drawing']):
  print('TEST',m,flush=True)
  try:
   with session(os.environ.get('PREFIX','side')+str(i)) as w:side(w,m)
  except Exception:traceback.print_exc()
