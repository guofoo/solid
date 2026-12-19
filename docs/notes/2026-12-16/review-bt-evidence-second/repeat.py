from lastBT import *
from finalprobes import creation360
from cross import circ
def obstacle(first,width,src='badbody',main=False):
 with window('failed'+str(width)+str(first)+str(src!='badbody'),src,width,main) as w:
  w.row('Extrude 1'); r.until(lambda:'overlap' in str(w.nodes()),'settled failure')
  w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Extrude 1')
  if not first:w.press('Sketch on Face')
  w.snap('obstacle');w.frame('obstacle')
  if width<=600:w.resize(1320);w.quiet()
  w.front()
  for x in [650,480,810,550,750,400]:
   w.click(x,450);w.quiet()
   if opened(w):break
  w.snap('end')
  print('END',w.folder.name,opened(w),[a['name']for a in json.loads(w.save('end'))['items']])
def long(width,first):
 with window('long'+str(width)+str(first),BOX,width) as w:
  w.row('Part 1');name='The housing that holds the long bearing on the left side of the assembly with the lubricator and the motor mounting plate'
  w.type_field('name',name);w.quiet();w.key('Escape');w.quiet();w.toggle_part(name);w.quiet()
  print('HIDDEN',json.loads(w.save('hidden'))['items'][0])
  if first:w.press('Sketch on Face')
  w.row('Box 1')
  if not first:w.press('Sketch on Face')
  w.snap('words');w.frame('words');w.toggle_part(name);w.snap('shown');w.resize(1320);w.quiet()
  if not first:w.press('Sketch on Face')
  w.front();mid(w);w.snap('clicked')
  if first:w.press('Sketch on Face')
  w.snap('end');print('END',w.folder.name,opened(w),[a['name']for a in json.loads(w.save('end'))['items']])
if __name__=='__main__':
 batch([(actual,(k,False)) for k in ('Value','X')]+[(creation360,(False,)),(circ,(False,))]+[(obstacle,(b,760))for b in (False,True)]+[(long,(width,b))for width in (483,760) for b in (True,False)])
