from lastBT import *
def exact(first,main):
 with window('sideimport'+str(first),'frustum',main=main) as w:
  w.row('replay-cone');w.snap('selected');w.key('Escape');w.front()
  if first:w.press('Sketch on Face')
  for x,y in [(650,440),(675,410),(655,460),(690,538)]:
   w.click(x,y);w.snap('picked'+str(x))
   if 'curved' in w.status() or 'face' in w.status().lower() and 'No face' not in w.status() or opened(w):break
  if not first:w.press('Sketch on Face')
  w.snap('answer');w.press('Top');w.quiet();mid(w);w.snap('opened')
def h20():
 with window('shownH20','P12U',600) as w:
  w.row('Linear Pattern 1');r.until(lambda:'lands off' in str(w.nodes()),'original pattern notice')
  w.key('Escape');w.quiet();w.toggle_part('Part 1');w.quiet();w.toggle_part('Part 2');w.quiet()
  w.row('Linear Pattern 1');w.snap('start');w.toggle_part('Part 1');w.quiet();w.row('Linear Pattern 1')
  r.until(lambda:'lands off' in str(w.nodes()),'pattern notice after show')
  w.snap('notice');w.toggle_part('Part 2');w.quiet();w.row('Union 1');w.snap('union')
def rolledplane(main,first):
 with window('backplane'+str(first),'plane',760,main) as w:
  w.row('Extrude 1');w.press('Roll Back');w.snap('back');w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Plane 1')
  if not first:w.press('Sketch on Face')
  w.snap('what')
  if not opened(w):
   w.press('Roll Forward');w.snap('forward');w.press('Sketch on Face');w.quiet()
   if not opened(w):w.row('Plane 1')
   w.snap('ended')
if __name__=='__main__':batch([(exact,(t,m))for t in (False,True) for m in (False,True)]+[(h20,())]+[(rolledplane,(m,t))for t in (False,True)for m in (False,True)])
