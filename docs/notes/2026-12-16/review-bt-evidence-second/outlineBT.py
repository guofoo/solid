from doors import *
def width(w,tag,v):
 if 'param2'not in listfields(w):w.snap('notpicked');return
 w.type_field('param2',v);w.snap(tag)
 s=w.status();d=w.save(tag)
 p=json.loads(d)['items'][-1]['sketch']['points']
 print('WIDTH',w.folder.name,tag,v,read(w,'param2') if 'param2'in listfields(w) else None,s[:100],p[1]['at'][0]-p[0]['at'][0],flush=True)
def make(w):
 start(w);w.press('Rectangle');pt(w,-30,-20);pt(w,30,20);w.press('Pick');pt(w,10,-20);w.snap('base')
def againwidth(how,main=False):
 with window('outline'+how,EMPTY,main=main)as w:
  make(w);width(w,'first','20')
  if how=='same':
   for i,v in enumerate(['20','20.0','2e1','0.7874in','20.0000004','20']):
    width(w,'again'+str(i),v)
   return
  if how=='undo':
   w.press('Undo');w.snap('change');pt(w,10,-20)
  elif how=='height':
   w.type_field('param3','30');w.snap('change')
  elif how=='point':
   p=json.loads((w.folder/'first.solid').read_bytes())['items'][-1]['sketch']['points']
   pt(w,*p[1]['at']);w.snap('corner')
   w.type_field('param0','25');w.snap('change')
  elif how=='drag':
   p=json.loads((w.folder/'first.solid').read_bytes())['items'][-1]['sketch']['points']
   u,v=p[1]['at']
   for k,uv in [('move',(u,v)),('down',(u,v)),('move',(u+4,v)),('move',(u+14,v)),('up',(u+14,v))]:
    x,y=xy(w,*uv);w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'wait=1')
   w.snap('change')
  d=json.loads(w.save('changed'));p=d['items'][-1]['sketch']['points']
  print('BEFORE',how,p[1]['at'][0]-p[0]['at'][0])
  if 'param2' not in listfields(w):
   w.press('Pick');pt(w,(p[0]['at'][0]+p[1]['at'][0])/2,p[0]['at'][1]);w.snap('again')
  width(w,'repeat','20')
def attached():
 with window('attached',Path(os.environ['PRIOR'])/'built/made.solid')as w:
  for j in range(2):
   w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Fit');w.quiet();w.press('Pick');w.quiet()
   if not j:w.click(630,420)
   else:
    for x,y in [(630,420),(650,420),(630,450),(600,400)]:
     w.click(x,y);w.quiet()
     if 'param2' in listfields(w):break
   w.snap('selected'+str(j));w.frame('selected'+str(j));width(w,'width'+str(j),'4.12345678');w.press('Finish Sketch');w.quiet()
   if not j:w.row('Box 1');w.edit('pos_x','25','moved')
def dimension():
 with window('driven',R/'dim/param01.solid') as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Fit');w.quiet();w.press('Pick');w.quiet()
  def edge():
   x,y,a,b=w.nodes('canvas')[0]['bounds']
   for dy in [-230,-155,-100,-65,-35,0,35,65,100,155,230]:
    w.click(round(x+a/2+10),round(y+b/2+dy));w.quiet()
    if 'param2' in listfields(w):break
   w.snap('attempt'+str(dy));w.frame('attempt')
  edge()
  if 'param2' not in listfields(w):return
  width(w,'first','20');w.press('Length 1 =',True);w.edit('param0','32','longer');edge();width(w,'again','20')
if __name__=='__main__':
 batch([(againwidth,(h,))for h in ['same','height','undo','point','drag']]+[(againwidth,('same',True)),(attached,()),(dimension,()),(shape,('point',)),(shape,('circ',))])
