from review import *
for mode in ['hand','size','picks','reject','gapT','gapP']+['burst'+str(i) for i in range(13)]:
 with session(mode) as w:
  w.line()
  fast=mode.startswith('burst')
  if mode.startswith('gap'):
   w.press('Line');w.at(20,40);w.at(40,40);w.key('Escape')
   w.press('Pick' if mode=='gapP' else 'Dimension')
   w.at(25,20);w.at(30,40,shift=mode=='gapP')
   if mode=='gapP':w.press('Dimension')
  elif mode=='picks':
   w.press('Pick');w.at(25,20);w.press('Dimension')
  else:w.place(fast)
  if not fast:w.state('ask');w.grab('ask')
  if mode=='size':w.size()
  if mode=='reject':w.save('before');w.state('afterSave')
  try:w.enter('0' if mode=='reject' else '12','size' if mode=='size' else 'value',fast=fast)
  except AssertionError:traceback.print_exc()
  if not fast:w.grab('after')
  w.save()
