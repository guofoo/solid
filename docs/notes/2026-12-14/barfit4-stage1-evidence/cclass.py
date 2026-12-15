from bclass import *
from fixtures import hand as folder
def keep(w,tag,photo=False):
 record(w,tag+'-wide')
 size(w,760)
 record(w,tag,photo)
 size(w,1320)
def saved(w,tag):
 w.press('Save')
 w.wait(lambda t:'Saved ' in t)
 keep(w,tag)
def toolstate(doc,tool):
 with window('C-'+doc+'-'+tool,parts/(doc+'.solid')) as w:
  size(w,1320)
  ready(w);w.press('Front');w.press('Fit')
  w.press(tool)
  keep(w,'prompt')
  x,y={'lug':(830,456),'branch':(520,450),'stack':(577,450)}[doc]
  w.click(x,y)
  keep(w,'pick',True)
  w.key('ReturnKey')
  record(w,'building')
  t=done(w);record(w,'final',False,t)
  keep(w,'created',True)
  if doc!='stack' and 'Created ' in str(bar(t)):
   saved(w,'save')
   w.press('Edges')
   keep(w,'edges')
   saved(w,'saveedges')
   w.key('Escape')
   keep(w,'cancel')
   w.press('Undo');done(w);keep(w,'undo')
   w.press('Redo');done(w);keep(w,'redo')
def ordinary():
 with window('C-plain',parts/'plainmixed.solid') as w:
  size(w,1320);ready(w)
  w.press('Sketch 6');w.press('Edit Sketch')
  w.press('Line');w.click(400,340);w.click(491,324);w.click(634,265)
  saved(w,'saveline')
  w.key('Escape')
  w.press('Box 1');keep(w,'row')
  for action in ['Fillet','Chamfer','Shell','Sweep','Loft','Mirror','Circular Pattern','Linear Pattern','Sketch on Face','Hole','Plane','Rib','Revolve Cut','Extrude Cut']:
   w.key('Escape');w.press(action);keep(w,'ask'+action.replace(' ',''))
   saved(w,'save'+action.replace(' ',''))
   w.key('Escape')
  w.press('Box 1');name='Counterbored mounting hole for the left hand bracket assembly near the rear rebate wall of the base plate'
  field(w,0,name)
  keep(w,'rename')
  w.key('Escape')
  t=w.ui()
  print(rows(t))
  if name in rows(t):w.press(name);keep(w,'longselect')
 with window('C-long',parts/'plainmixed.solid') as w:
  size(w,1320);ready(w)
  w.press('Sketch 6')
  field(w,0,'Row of three clearance holes along the long edge of the plate spaced thirty millimetres apart for the M8 cap screws that hold the cover plate and the hinge')
  keep(w,'rename')
  w.press('Edit Sketch');w.press('Finish Sketch');keep(w,'finish')
  w.press('Edit Sketch');w.press('Box 1');keep(w,'row')
  w.press('Undo');keep(w,'undo')
  w.press('Redo');keep(w,'redo')
if __name__=='__main__':
 for doc in sys.argv[1:]:
  if doc=='ordinary':ordinary();continue
  for tool in ['Chamfer','Fillet']:
   toolstate(doc,tool)
