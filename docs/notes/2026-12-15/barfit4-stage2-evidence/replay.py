from extras import hand
from cclass import toolstate
from bclass import *
def count():
 with window('count6',parts/'P3.solid') as w:
  size(w,760)
  t=ready(w)
  w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
  field(w,3,'6')
  record(w,'after',True,w.wait(lambda t:'2 of 6 cut' in t and not busy(t)))
  size(w,1000);record(w,'wider',True)
 with window('mixed',parts/'P6U.solid') as w:
  size(w,760)
  t=ready(w)
  print(rows(t))
  w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
  record(w,'selected',True)
  w.press(next(i for i in rows(t) if i.startswith('Union 1')))
  record(w,'union',True)
  w.press('Fit');record(w,'fit',True)
  w.key('Escape');w.press('Fillet');record(w,'picker',True)
  w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
  record(w,'operand',True)
  w.key('Escape');w.press(next(i for i in rows(t) if i.startswith('Linear Pattern 1')))
  record(w,'read',True)
def faces():
 for wd in [760,1000,1320]:
  with window('face'+str(wd),parts/'face3.solid') as w:
   size(w,wd);ready(w);edit(w)
   w.press('Finish Sketch')
   t=w.wait(lambda t:'Extrude makes a separate body' in t and not busy(t))
   record(w,'answer',True,t)
   edit(w);w.press('Box 1')
   t=w.wait(lambda t:'Extrude makes a separate body' in t and not busy(t))
   record(w,'row',True,t)
   w.press('Fit');record(w,'fit',True)
def replays():
 count()
 for tag,wd,n in [('P3',760,6),('byhand6',1320,1),('P6',1000,1)]:hand(tag,wd,n)
 faces()
 for d,t in [('stack','Chamfer'),('stack','Fillet'),('lug','Fillet')]:toolstate(d,t)
if __name__=='__main__':replays()
