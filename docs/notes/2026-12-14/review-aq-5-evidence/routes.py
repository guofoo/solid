exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
def src5(k):return r/'parts'/'ownstep.solid' if k=='ownstep' else file(k)
def after(k,p):
 return r/'windows'/f'{p}-base-{k}'/f'base-{k}.solid'
def sketch(k):return 'Sketch 2' if k=='tie' else 'Sketch 1'
def go(v,k):
 t=ready(v)
 return steps(v,['Front','Fit',newpick(t,sketch(k)),'Edit Sketch','Pick'],'e')
def width(k,p):
 f=src5(k)
 with ArcWindow(p,'base-'+k,f) as v:
  t=ready(v);print('OPEN',k,p,treerows(t),bar(t))
  t=steps(v,['Sketch 1','Edit Sketch','Diameter 1 = 20 mm',('field',2,'24'),fin] if k=='tie' else ['Box 1',('field',1,'53' if k=='ownstep' else '50')],'w')
  result(v);save(v);go(v,k);step(v,('snap','front'),'front')
def action(k,p,what):
 f=after(k,p)
 with ArcWindow(p,what+'-'+k,f) as v:
  t=go(v,k)
  x,y={'ref2':(446,545),'dist2':(1033,470),'tie':(1030,474),'ownstep':(1035,470)}.get(k,(446,504))
  if what=='type':
   label=next(s.split('"')[1] for s in t.splitlines() if 'button "Length ' in s)
   t=steps(v,[label,('field',2,'11')],'d')
  else:
   t=steps(v,[('pix',x,y),'Release Reference' if what=='release' else 'Replace Reference'],'r')
   if what=='replace' and 'Pick the replacement' in t:t=step(v,('pix',450 if x>740 else 1033,647 if k=="ref" else (474 if k=="tie" else 510)),'rep')
  print('EFFECT',what,k,p,bar(t),flush=True)
  t=step(v,fin,'fin');result(v);save(v,'changed')
  if f.read_bytes()!=(v.dir/'changed-saved.solid').read_bytes():
   t=step(v,'Undo','undo')
   result(v,id='undo-r');save(v,'undone')
   print('UNDO',what,k,p,bar(t),f.read_bytes()==v.path.read_bytes())
  else:print('KEPT',what,k,p)
def changed(k,p,what):return r/'windows'/f'{p}-{what}-{k}'/'changed-saved.solid'
def repeat(k,p,what):
 f=changed(k,p,what) if what!='base' else after(k,p)
 with ArcWindow(p,'check-'+what+'-'+k,f) as v:
  t=ready(v);result(v);save(v)
  print('REOPEN',k,p,what,treerows(t),f.read_bytes()==v.path.read_bytes(),flush=True)
for arg in sys.argv[1:]:
 what,ks=arg.split(':')
 for k in ks.split(','):
  for p in ['old','new']:
   try:
    if what=='base':width(k,p)
    elif what=='check':
     for kind in ['base','release','replace','type']:repeat(k,p,kind)
    else: action(k,p,what)
   except (AssertionError,IndexError,StopIteration,FileNotFoundError) as e:print('STOP',k,p,what,str(e)[:140],flush=True)
