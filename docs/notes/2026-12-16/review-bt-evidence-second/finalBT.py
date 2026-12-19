from lastBT import *
def frustum(first):
 with window('frustumflat'+str(first),'frustum') as w:
  w.press('Front');w.quiet()
  if first:w.press('Sketch on Face')
  mid(w)
  if not first:w.press('Sketch on Face')
  w.snap('wall');a=w.status()
  w.save('saved');w.press('Top');w.quiet();mid(w);w.snap('top')
  print('FRUSTUM',first,a,w.status(),opened(w))
def multi():
 with window('multipleflat','branch') as w:
  w.row('Box 1');w.row_click('Cylinder 1',True,True);w.quiet();w.press('Sketch on Face');w.snap('selected');w.save('partial')
  w.press('Top');w.press('Fit');w.quiet()
  for x,y in [(0,0),(-84,0),(-106,55),(102,57)]:
   mid(w,x,y)
   if opened(w):break
  w.snap('opened')
def centre(n):
 with window('centresize'+str(n),EMPTY) as w:
  start(w);w.press('Centre Rectangle');pt(w,0,0)
  x=set5()[n]+' x 15'
  w.type_field('sketch_size',x,False);w.rc('mouse','k=move','x=720','y=410','wait=1');w.snap('preview');w.key('ReturnKey');w.snap('out')
  d=json.loads(w.save('after'));print('CENTRE',x,[(c['type'],c.get('value')) for i in d['items'] if 'sketch' in i for c in i['sketch']['constraints'] if 'value' in c])
def minspace(k):
 with window('minimum'+k,R/'rad.solid' if k=='axis' else BOX) as w:
  w.front();w.press('Linear Pattern');w.row('Hole 1' if k=='axis' else 'Box 1')
  if k=='edge':w.click(650,409);w.quiet()
  w.type_field('feature_pick_value','0.000001');w.quiet();w.type_field('feature_pick_count','3');w.snap('received',False);w.snap('settled');w.save('made')
  print('MIN',k,json.loads(w.doc.read_bytes())['items'][-1].get('pattern'))
if __name__=='__main__':batch([(frustum,(first,)) for first in (True,False)]+[(multi,())]+[(centre,(n,)) for n in range(5)]+[(minspace,(k,)) for k in ['X','edge','axis']])
