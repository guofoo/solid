from lastBT import *
from finalprobes import creation360
from cross import circ
def obstacle(first,width,src='badbody',main=False):
 with window('again'+str(width)+str(first)+str(src!='badbody'),src,width,main) as w:
  w.row('Extrude 1'); r.until(lambda:'overlap' in str(w.nodes()),'settled failure')
  w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Extrude 1')
  if not first:w.press('Sketch on Face')
  w.snap('obstacle');w.frame('obstacle')
  w.resize(1320);w.quiet();w.quiet()
  w.front()
  for x in [650,480,810,550,750,400]:
   w.click(x,450);w.quiet()
   if opened(w):break
  w.snap('end');assert opened(w)
  print('END',w.folder.name,opened(w),[a['name']for a in json.loads(w.save('end'))['items']])

batch([(obstacle,(b,width)) for width in [760,483,600,1320]for b in [False,True]])
