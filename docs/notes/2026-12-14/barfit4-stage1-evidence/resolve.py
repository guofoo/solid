from routes import *
def replay(k):
 doc='matched'+str(k)
 with window('settle'+str(k),parts/(doc+'.solid')) as w:
  size(w,760);ready(w)
  def measure(label):
   t=w.wait(lambda t:sum('(failed)' in r for r in rows(t))==k and not busy(t))
   record(w,label,True,t)
  w.press('Sketch 6');field(w,0,'Row of three clearance holes along the long edge of the plate spaced thirty millimetres apart for the M8 cap screws that hold the cover plate and the hinge')
  measure('rename')
  w.press('Edit Sketch');w.press('Finish Sketch');measure('finish')
  w.press('Edit Sketch');w.press('Box 1');measure('row')
  w.press('Undo');measure('undo')
  w.press('Redo');measure('redo')
 with window('stable'+str(k),parts/(doc+'.solid')) as w:
  size(w,760);ready(w);edit(w)
  w.press('Line');w.click(289,340);w.click(341,324);w.click(421,265)
  w.press('Save');record(w,'saveline',True,w.wait('Saved '))
  w.key('Escape');w.press('Box 1');measure('row')
  w.key('Escape');w.press('Fillet');measure('askFillet')
def face(k):
 d=sketch(simple() if k==0 else fail(simple(),k),'under')
 i=d['items'][-1]
 i['sketch']['points'][0]['at']=[0.,0.];i['sketch']['plane']='xz';i['position']=[0.,5.,0.]
 save(d,'face'+str(k))
 with window('face'+str(k),parts/('face'+str(k)+'.solid')) as w:
  for wd in [760,1000,1320]:
   size(w,wd)
   if wd==760:record(w,'loaded',t=ready(w))
   edit(w);w.press('Finish Sketch')
   record(w,'early'+str(wd))
   record(w,'answer'+str(wd),True,done(w))
def scroll():
 with window('scroll50',parts/'P50.solid') as w:
  size(w,760);t=ready(w);w.press(next(n for n in rows(t) if n.startswith('Linear Pattern')))
  for wd in [760,1000,1320]:
   size(w,wd)
   for j in range(7):
    w.rc('mouse','k=scroll','x='+str(wd-120),'y=450','dy='+str(-4000 if j==0 else 400),'wait=1')
    record(w,str(wd)+'-'+str(j),True)
if __name__=='__main__':
 for k in [1,3]:replay(k)
 for k in [0,3]:face(k)
 scroll()
