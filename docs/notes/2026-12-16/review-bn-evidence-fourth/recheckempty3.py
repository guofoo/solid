from more3 import *
for control in ['main','second']:
 os.environ['APP']=str((D/(control+'Solid')).resolve())
 with session(control+'-emptyagain',big()) as w:
  prepare(w,True);w.size();w.enter('0','size');idle(w);w.state('refused')
  w.key('Backspace');a=w.state('back')
  if a['value'] is not None:
   w.hit(valueNode(w));w.state('value');w.text('9');w.state('after')
  w.save()
