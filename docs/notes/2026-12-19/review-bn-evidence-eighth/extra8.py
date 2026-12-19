from number8 import *
def side(w,n,op):
 start(w);w.press('Pick')
 mouse(w,'dblclick',(829,489) if n==2 else (704,377),80.,wait=True)
 stable(w);sample(w,'open')
 if op.startswith('mirror'):
  w.key('ArrowRight');w.text('7');sample(w,'extra');w.key('Backspace');sample(w,'mirrored')
 if op not in ('noback','undo','empty') and op!='mirrorvalue':w.size()
 sample(w,'focus')
 if op in ('mirrorback','noback','mirrorvalue','empty'):
  w.key('KeyA','logo=1');w.key('ArrowLeft');sample(w,'left');w.key('Backspace')
 if op=='mirrordel':
  w.key('KeyA','logo=1');w.key('ArrowRight');sample(w,'right');w.key('Delete')
 if op in ('mirrorundo','undo'):
  w.text('44');sample(w,'edited');w.key('KeyZ','logo=1')
 if op in ('mirrorappend','sizeappend'):
  if op=='sizeappend':w.enter(same,'size',None)
  w.key('ArrowRight');w.text('7');sample(w,'edited');w.key('Backspace')
 sample(w,'exit');w.key('ReturnKey');stable(w);sample(w,'answer');saved(w)
for n in [2,200]:
 for op in ['mirror','mirrorback','mirrordel','mirrorundo','mirrorappend','mirrorvalue','noback','empty','undo','sizeappend']:
  probe('side-'+str(n)+'-'+op,precision(n),side,n,op)
