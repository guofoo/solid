from otherdoors import *
from thresholds import nearby
def fresh():
 with window('newfile',two_boxes())as w:
  w.row('Box 1');a=w.save('source')
  clickfield(w,'pos_x');replace(w,'pos_x','2.123457')
  for tag in ['prompt','discard']:
   b=w.find_button('New');w.rc('ui','act',f'node={b["id"]}','press','wait=1');w.snap(tag)
  assert not any('object_list'in n['path'] for n in w.buttons())
  w.press('Box');w.snap('new');clickfield(w,'pos_x');w.key('Tab');w.snap('tab')
  print('REPLACED',a==w.doc.read_bytes())
def groove(main):
 with window('groove',TREE/'demos/fixtures/v034-shaft.solid',main=main)as w:
  w.row('Chamfer 1');r.until(lambda:'60879.877' in str(w.nodes()),'shaft volume');w.row('Sketch 2');w.press('Edit Sketch');w.quiet();w.press('Revolve Cut');w.quiet()
  w.rc('ui','act','q=role=menu_item name="Horizontal axis"','press','wait=1')
  r.until(lambda:'60790.341' in str(w.nodes()),'groove exact')
  w.snap('made');w.frame('made');w.save('made')
  for j,v in enumerate(['359.9999996','360','360.0000004']):
   w.edit('param0',v,'value'+str(j));w.snap('saved'+str(j))
def worker(how):
 n=64;num=2.123456789
 s=dict(plane='xy',points=[],curves=[],constraints=[],outlines=[],next_ids=[n+1]*3)
 for i in range(1,n+1):
  diameter=num if i==1 else 2
  s['points'].append(dict(id=i,at=[i*5,0]))
  s['curves'].append(dict(id=i,number=i,type='circle',center=i,radius=diameter/2))
  s['constraints'].append(dict(id=i,number=i,type='diameter',curve=i,value=diameter))
  s['outlines'].append(dict(id=i,curves=[i]))
 src=R/'many.solid'
 src.write_text(json.dumps(dict(format='solid-document',version=31,units='mm',next_id=2,items=[dict(id=1,name='Sketch 1',position=[0]*3,rotation=[0]*3,color=[138,160,186],visible=True,sketch=s)])))
 with window('worker'+how,src) as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Diameter 1 =',True);w.snap('start')
  w.save('initial')
  if how=='back':
   clickfield(w,'param0');alltext(w);w.key('ArrowLeft');w.key('Backspace');assert read(w,'param0')=='2.123457';w.key('ReturnKey')
  else:
   w.type_field('param0','2.123457')
   if how=='next':w.type_field('param0','2.876543211')
   if how=='escape':w.type_field('param0','2.876543211',False);w.key('Escape')
  if how!='fast':w.snap('settled')
  d=json.loads(w.save('after'));w.snap('after')
  print('WORKER',how,d['items'][0]['sketch']['constraints'][0],d['items'][0]['sketch']['curves'][0],flush=True)
if __name__=='__main__':
 batch([(fresh,())]+[(worker,(h,))for h in ['back','fast','next','escape']]+[(groove,(m,)) for m in (False,True)]+[(door,('nothing','ReturnKey',True))]+[(door,(m,'ReturnKey',True,k))for m in ['leftBack','remote']for k in ['length','position']]+[(bind,('twice',True))])
