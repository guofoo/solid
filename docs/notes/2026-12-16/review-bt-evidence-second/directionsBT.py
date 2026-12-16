from fieldsBT import *
from exercise import opened,mid
def planeprobe(width,first,j,main=False):
 with window('repair'+str(width)+str(first)+str(j),'badplane',width,main) as w:
  if j==1:
   w.row('Plane 1');r.until(lambda:'Curve 999' in str(w.nodes()),'plane failure reported');w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row_click('Plane 1',True)
  if not first:w.press('Sketch on Face')
  w.snap('early',False)
  r.until(lambda:'Curve 999' in w.status(),'plane failure in bar')
  w.snap('failed');s=w.status()
  if 'was still' in s:w.row('Plane 1');w.snap('second')
  w.key('Escape');w.row('Plane 1');w.press('Use Pick');w.snap('use')
  if width==483:w.resize(1320)
  w.front()
  if j==1:
   w.click(650,409);w.snap('try')
   if 'Updated Plane' not in w.status():
    w.key('Escape');w.row('Plane 1');w.press('Use Pick');w.front()
  if 'Updated Plane' not in w.status():mid(w)
  w.snap('repair')
  if 'Updated Plane 1' in w.status():
   w.key('Escape');w.row('Plane 1')
   r.until(lambda:'Finding plane' not in str(w.nodes()),'finished plane')
   w.press('Sketch on Face');w.snap('sketch')
  print('REPAIR',width,first,j,main,s,opened(w),w.status(),flush=True)
def retry(width,first,roll):
 with window('retry'+str(width)+str(first)+str(roll),'a-done',width) as w:
  if roll:w.row('Fillet 1');w.press('Roll Back');w.quiet();w.key('Escape');w.quiet()
  else:w.toggle_part('Part 1');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Fillet 1' if roll else 'Extrude 1')
  if not first:w.press('Sketch on Face')
  w.snap('refusal')
  if roll:w.press('Roll Forward')
  else:w.toggle_part('Part 1')
  w.quiet();w.press('Sketch on Face');w.snap('again')
  if width!=1320:w.resize(1320);w.quiet()
  w.press('Top');w.quiet();w.click(600,360);w.snap('end')
  print('RETRY',width,first,roll,opened(w))
def zero(main):
 with window('zero',BOX,main=main) as w:
  w.row('Box 1');probe(w,'pos_x',['0.0000009','0','0.0'])
def angle(main):
 with window('roundvalue',R/'dim/param01.solid',main=main) as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Length 1 =',True);w.snap('num')
  probe(w,'param0',['19.987654','19.9876540'])
def failed(first,main):
 with window('unbuilt'+str(first),'badbody',760,main) as w:
  w.row('Extrude 1')
  r.until(lambda:'overlap' in str(w.nodes()),'overlap failure')
  w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Extrude 1')
  if not first:w.press('Sketch on Face')
  w.snap('obstacle');w.frame('obstacle')
  w.resize(1320);w.front()
  for x in [650,480,810,550,750,400]:
   w.click(x,450);w.quiet()
   if opened(w):break
  w.snap('end')
if __name__=='__main__':batch([(fn,(m,)) for m in (False,True) for fn in [zero,angle]]+[(failed,(first,m)) for m in (False,True) for first in (True,False)]+[(planeprobe,(width,first,j)) for width in (1320,483,760) for first in (True,False) for j in (0,1)]+[(retry,(width,b,k)) for width in (1320,483,760) for b in (False,True) for k in (False,True)])
