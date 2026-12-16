from fieldsBT import *
from exercise import narrow
def testsize(kind,n,main=False):
 with window('size'+kind+str(n),EMPTY,main=main) as w:
  start(w)
  x=set5()[n]
  if kind=='fillet':
   w.press('Rectangle');pt(w,-30,-20);pt(w,30,20);w.press('Pick');pt(w,-30,-20)
   w.type_field('sketch_size',x,False);w.press('Sketch Fillet')
  else:
   w.press('Circle');pt(w,0,0);w.type_field('sketch_size',x,False)
   w.rc('mouse','k=move','x=720','y=410','wait=1');w.snap('preview');w.key('ReturnKey')
  w.snap('out');d=json.loads(w.save('after'))
  print('SIZE',kind,main,x,[(c['type'],c.get('value')) for i in d['items'] if 'sketch' in i for c in i['sketch']['constraints'] if 'value' in c])
def diagonal(main=False):
 with window('diag',R/'point/base.solid',main=main) as w:
  data=json.loads(w.doc.read_bytes())
  print('initial',data['items'][0]['sketch']['points'])
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Pick');w.quiet();w.snap('open');w.frame('open')
def hide(main):
 with window('hideagain','P6U',760,main) as w:
  w.row('Linear Pattern 1');w.snap('start');w.key('Escape');w.quiet()
  w.toggle_part('Part 1');w.snap('hide');w.toggle_part('Part 2');w.snap('hide2')
  w.press('Fit');w.snap('fit')
def circ(main):
 with window('boundary',BOX,main=main) as w:
  w.row('Box 1');w.edit('pos_x','100','move')
  w.key('Escape');w.press('Circular Pattern');w.row('Box 1');w.snap('form')
  w.type_field('feature_pick_value','360');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis')
  w.snap('created');w.save('created')
  w.press('Top');w.press('Fit');w.quiet();w.frame('full');probe(w,'param4',['359.9999996','360']);w.frame('again')
if __name__=='__main__':
 batch([(shape,(k,True)) for k in ['point','dim','circle-size','rect','circ']]+[(testsize,(k,j)) for k in ['circle','fillet'] for j in range(5)]+[(testsize,('circle',1,True))]+[(diagonal,(False,)),(hide,(False,)),(hide,(True,)),(circ,(False,)),(circ,(True,))])
