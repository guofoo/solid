from doors import *
def two_boxes():
 d=json.loads(BOX.read_bytes());d['next_id']=3
 d['items'][0]['position']=[2.123456789,3.987654321,0]
 d['items'].append(dict(d['items'][0],id=2,name='Box 2',visible=True,position=[2.123456711,93.987654321,0]))
 p=R/'two.solid';p.write_text(json.dumps(d));return p
def bind(name,main=False):
 with window('bind'+name,two_boxes(),main=main)as w:
  w.row('Box 1');a=w.save('a');w.snap('pre')
  if name.startswith('added'):
   w.press('Box');w.quiet();w.row('Box 3');w.snap('added')
  clickfield(w,'pos_x')
  if name!='none':replace(w,'pos_x','2.123457')
  if name=='cancel':w.key('Escape');w.quiet()
  if name=='twice':
   clickfield(w,'pos_y');replace(w,'pos_y','3.987654')
  if name=='remote':
   w.type_field('pos_y','3.987654',False);w.snap('second',False)
  if name in ['plain','none','cancel','via','Tab','undo','drag']:
   if name=='via':replace(w,'pos_x','11');replace(w,'pos_x','2.123457')
   if name=='Tab':w.key('Tab')
   if name=='undo':w.press('Undo');w.quiet()
   if name=='drag':
    alltext(w);x,y,a1,b1=field(w,'pos_x')['bounds']
    for kind,xx in [('down',x+14),('move',x+45),('up',x+45)]:w.rc('mouse','k='+kind,'x='+str(int(xx)),'y='+str(int(y+b1/2)),'wait=1')
   w.row('Box 2');w.snap('rebound');clickfield(w,'pos_x');w.snap('focus');w.key('ReturnKey');w.quiet()
   w.row('Box 1');clickfield(w,'pos_x');w.key('Tab');w.quiet()
  elif name.startswith('added'):
   w.press('Undo');w.snap('undo')
   if any(n['name']=='Box 3'for n in w.buttons()):w.press('Undo');w.snap('undo2')
   w.row('Box 2');w.snap('returned');clickfield(w,'pos_x');w.key('Tab');w.quiet()
  elif name=='new':
   b=w.find_button('New');w.rc('ui','act',f'node={b["id"]}','press','wait=1');w.snap('new')
   print('NEW',[(n.get('name'),n.get('text'))for n in w.buttons() if n.get('name') in ['Discard','Cancel','Save','Don’t Save',"Don't Save"]])
   if any(n.get('name')=='Discard'for n in w.buttons()):w.press('Discard');w.snap('discarded')
   if not any('object_list' in n['path']for n in w.buttons()):
    w.press('Box');w.snap('fresh');clickfield(w,'pos_x');w.key('Tab');w.snap('tab')
   print('NEWBYTES',a==w.doc.read_bytes());return
  b=w.save('b');w.snap('post')
  print('BOUND',w.folder.name,a==b,[(it['name'],it['position'])for it in json.loads(b)['items']],flush=True)
if __name__=='__main__':
 batch([(door,(mode,leave,False))for mode in ['rightDel','leftBack','remote','via'] for leave in ('Tab','click','Save')]+[(door,(m,'ReturnKey',False)) for m in ['endchar','focus','drag','nothing']]+[(door,('cancel','Escape',False))]+[(door,(m,'ReturnKey',False,k)) for k in ['position','length'] for m in ['leftBack','same','endchar','undo','remote']]+[(bind,(name,))for name in ['none','plain','cancel','via','Tab','undo','drag','twice','remote','added','new']])
