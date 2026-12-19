from gatewin import *
def dim(w,r):
 w.press('Pick');w.key('Escape')
 if r=='T':w.press('Dimension')
 w.click(776,562)
 if r=='T':w.click(1010,620)
 else:w.press('Dimension')
def reopen(w,quick=False):
 w.click(776,350,dbl=True,fast=quick)
def check_orders(w,m):
 if m in ('T','P'):
  dim(w,m);observe(w,'placement')
  w.text('1',True);w.text('4',True);s=observe(w,'attempt')
  w.key('ReturnKey');observe(w,'Return')
  answer(w);observe(w,'answered');w.grab('answer')
  w.save('unchanged')
  dim(w,m);s=observe(w,'retry')
  if s['focus']=='Value':
   w.enter('14');w.save()
 if m in ('D','all'):
  if m=='all':
   for r in 'TP':
    dim(w,r);observe(w,'placement'+r)
    w.text('1',True);w.text('4',True);s=observe(w,'attempt'+r);w.key('ReturnKey');observe(w,'Return'+r)
   w.press('Pick');w.key('Escape')
  reopen(w,True);w.text('1',True);w.text('4',True);s=observe(w,'immediate')
  if s['value']=='14':
   w.key('ReturnKey');observe(w,'return')
   w.key('Tab');observe(w,'tab')
   w.click(450,600);observe(w,'click')
   w.key('KeyS','logo=1');observe(w,'save')
  w.grab('pending')
  answer(w);s=observe(w,'answered');w.grab('answer')
  if s['value']=='14':
   w.key('ReturnKey');observe(w,'retaken')
  else:
   reopen(w);s=observe(w,'retry')
   if s['focus']=='Value':w.enter('14')
  w.save('after')
 if m in ('B','all'):
  answer(w)
  w.press('Pick');w.key('Escape');reopen(w);s=observe(w,'ask before')
  if s['focus']!='Value':w.grab('miss');return
  w.enter('16');w.press('Pick');w.key('Escape');reopen(w);s=observe(w,'second ask')
  if s['focus']!='Value':w.grab('miss');return
  w.press('Undo',fast=True);w.text('1',True);w.text('8',True);s=observe(w,'under')
  if s['value']=='18':
   w.key('ReturnKey');observe(w,'underReturn')
   w.key('Tab');observe(w,'underTab')
   w.click(450,600);observe(w,'underClick')
   w.key('KeyS','logo=1');observe(w,'underSave')
  answer(w);s=observe(w,'after undo gate')
  if s['value']=='18' and s['focus']=='Value':w.key('ReturnKey');observe(w,'confirm')
  w.save('undoFile')
import gatewin
gatewin.action=check_orders
for m in sys.argv[1:]:
 try:go(m)
 except Exception:traceback.print_exc()
