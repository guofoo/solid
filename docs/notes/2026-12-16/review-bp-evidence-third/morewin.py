from extra import *
def replay(case,control):
 lab=('parent-' if control else '')+'more-'+case
 row='Linear Pattern 1';mir='Mirror 1';finish='Chamfer 1'
 d=data(E/'side-double/before.solid')
 if case in ['again','reuse','fail','old','oldgrid','duplicate','rename-late']:
  d=data(E/('rename/before.solid' if case not in ['old','oldgrid'] else 'side-double/one.solid' if case=='old' else 'legacy/saved.solid'))
  if case=='old':d=data(Path(os.environ['PREV'])/'side-double/one.solid')
  if case=='oldgrid':d=data(Path(os.environ['PREV'])/'legacy/saved.solid')
 elif case in ['triple','twomir','original','original-inner']:
  d['items'].pop()
  if case in ['triple','twomir']:
   if case=='twomir':
    d['items'].pop(3);d['items'][-1]['mirror']['source']=3
    for p in d['items'][0]['sketch']['points']:p['at'][1]=-8.
   i=copy.deepcopy(d['items'][-1]);i.update(id=6,name='Mirror 2');i['mirror'].update(plane='xy',source=5)
   d['items'].append(i);d['next_id']=7
 with win(make(lab+'-in',d),lab,control) as w:
  if case in ['triple','twomir','original','original-inner']:
   w.view('Top',math.sqrt(5600))
   x,y={'triple':(8,16),'twomir':(8,8),'original':(-12,-16),'original-inner':(8,0)}[case]
   w.hit(x,y);w.show('picked');assert 'Selected edge' in w.all;w.press('Chamfer')
  w.focus(finish,'start');w.write('before')
  if case=='oldgrid':return
  if case in ['triple','twomir']:
   w.press('Mirror 2','Remove Feature');w.focus(finish,'afterouter');w.write('outer')
   w.focus(mir,'rename');getfield(w,'name','Inner mirror');mir='Inner mirror'
  if case in ['triple','twomir','original','original-inner','branch']:
   w.press(mir,'Remove Feature');w.focus(finish,'aftermiddle');w.write('middle')
  if case=='branch':
   w.press('Undo');w.focus(row,'standing');w.press('Remove Feature');w.stable();w.show('refusal')
   getfield(w,'name','After undo');w.focus(finish,'changed');w.press('Redo');w.stable();w.show('refusedredo')
  elif case!='twomir':
   if case=='again':
    w.press(row,'Remove Feature');w.focus(finish,'first');w.write('first')
    w.press('Undo');w.focus(finish,'revived')
   w.focus(row,'panel');getfield(w,'name','New grid')
   w.press('New grid','Remove Feature');w.stable();w.show('action');w.focus(finish,'gone')
   if case in ['reuse','rename-late','fail','duplicate']:
    if case=='reuse':
     w.focus('Sketch 1','sketch');getfield(w,'name','New grid')
    elif case=='rename-late':
     w.focus('Hole 1','hole');getfield(w,'name','Ports')
    elif case=='duplicate':
     w.focus('Part 1','part');w.press('Duplicate');w.stable();w.show('copied')
    elif case=='fail':
     w.focus('Box 1','seed');getfield(w,'param0','8');w.focus('Hole 1','failedhole')
   w.focus(finish,'changed');w.press('Undo');w.focus(finish,'undo');w.press('Redo');w.focus(finish,'redo')
  z=w.write('saved')
 checkback(z,lab,finish,control)
for case in sys.argv[2:]:
 try:replay(case,bool(int(sys.argv[1])))
 except Exception:traceback.print_exc()
