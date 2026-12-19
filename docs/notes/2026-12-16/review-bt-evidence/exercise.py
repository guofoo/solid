from drive import *
import csv,ast
def opened(w):return any(n.get('name')=='Finish Sketch' for n in w.buttons())
def mid(w,x=0,y=0):
 a,b,c,d=w.nodes('canvas')[0]['bounds'];w.click(round(a+c/2+x),round(b+d/2+y));w.quiet()
def begin(w,t,first):
 if t['target']=='past rollback':
  w.row('Fillet 1');w.press('Roll Back');w.quiet();w.key('Escape');w.quiet()
 if first:w.press('Sketch on Face')
 if t['click'].startswith('['):w.click(*ast.literal_eval(t['click']));w.quiet()
 else:w.row(t['click'])
 if not first:w.press('Sketch on Face')
 w.quiet()
def exercise(t,first,i):
 name=t['target'];name0=t['window']+str(first)
 with window('side'+name0,t['fixture']) as w:
  w.press(t['view']);w.quiet()
  begin(w,t,first)
  w.snap('obstacle')
  step=['Save','Escape','Measure','Undo','another'][i%5]
  if step=='Save':w.save('step')
  elif step=='Escape':w.key('Escape')
  elif step=='another':
   if name in ('absent solid','failed','failed sketch row'):w.row('Box 1' if name!='failed sketch row' else 'Extrude 1')
   else:w.press('Top');w.quiet();mid(w)
  else:w.press(step)
  w.snap('after')
  if not opened(w):
   w.key('Escape');w.quiet()
   if name in ('hidden','hidden row'):w.toggle_part('Part 1');w.quiet()
   elif name=='past rollback':w.press('Roll Forward');w.quiet()
   elif name=='sphere':w.press('Box');w.quiet();w.row('Box 1');w.press('Fit');w.quiet()
   w.key('Escape');w.quiet()
   w.press('Sketch on Face')
   if name in ('cone','cylinder','import curve','hole wall','fillet','edge of blend','past rollback'):
    w.press('Top');w.quiet()
   else:w.press('Front');w.quiet()
   for x,y in [(650,425),(600,360),(550,500),(420,440),(805,430),(520,420),(700,455),(615,450),(400,400)]:
    if opened(w):break
    w.click(x,y);w.quiet()
  w.snap('final')
  print('SIDE',name0,name,step,opened(w),w.status(),flush=True)
def narrow(width,first,case,main=False):
 src={'lost':'badplane','roll':'a-done','hide':'hidden','failed':'badbody','wall':'cylinder','roplane':'plane','nested':'a-done','failedroll':'F'}[case]
 with window('narrow'+str(width)+case+str(first),src,width,main) as w:
  name={'lost':'Plane 1','roplane':'Plane 1','roll':'Fillet 1','hide':'Box 1','failed':'Extrude 1','nested':'Extrude 1','failedroll':'Fillet 2'}.get(case)
  if case=='nested':w.toggle_part('Part 1');w.quiet()
  if case in ('roll','failedroll','roplane'):
   w.row(name);w.press('Roll Back');w.quiet();w.key('Escape');w.quiet()
  if case=='wall':w.front()
  if first:w.press('Sketch on Face')
  if name:w.row(name)
  else:mid(w)
  if not first:w.press('Sketch on Face')
  w.snap('refusal');w.frame('refusal');s=w.status()
  if case=='lost':
   w.key('Escape');w.quiet();w.row(name);w.press('Use Pick');w.front()
   w.click(*[int(v)+4 for v in w.nodes('canvas')[0]['bounds'][:2]]);w.snap('badpick')
   if 'Use Pick' in [n['name'] for n in w.buttons()] and 'Click the new' not in w.status() and 'Pick a flat' not in w.status():w.press('Use Pick')
   mid(w);w.snap('repair')
   w.press('Sketch on Face');w.snap('retry')
   if not opened(w):w.row(name)
  elif case in ('roll','failedroll','hide','nested'):
   if case in ('roll','failedroll'):w.press('Roll Forward')
   else:w.toggle_part('Part 1')
   w.snap('step');w.press('Sketch on Face');w.snap('retry')
   w.press('Top');w.press('Fit');w.quiet();mid(w)
  elif not opened(w):
   w.press('Top');w.press('Fit');w.quiet();mid(w)
  if not opened(w):
   for x in [-22,22,-55,55,-90,90]:
    mid(w,x)
    if opened(w):break
  w.snap('end');print('SHORT',width,case,first,s,'=>',opened(w),w.status(),flush=True)
def stale(variant):
 with window('stale'+str(variant),'lc2') as w:
  w.press('Top');w.row('Chamfer 1');w.type_field('param0','2.8')
  if variant==2:w.key('Escape')
  if variant!=1:w.press('Sketch on Face')
  w.click(500,430)
  if variant==1:w.press('Sketch on Face')
  w.snap('first',False);w.snap('settled')
  if not opened(w):w.click(500,430);w.snap('again')
  print('STALE',variant,w.status(),opened(w))
if __name__=='__main__':
 targets=[t for t in csv.DictReader((E/'faces.tsv').open(),delimiter='\t') if t['route']=='T' and t['target'] not in ['rebuild','flat','rollback','plane','hidden plane','top cylinder','nested face','imported','approximate','unresolved plane']]
 batch([(stale,(j,)) for j in range(3)]+[(narrow,(width,first,k)) for width in (1320,483,760) for k in ['roplane','nested','failedroll','lost','failed','wall','hide','roll'] for first in [True,False]]+[(exercise,(t,b,i+2*int(b))) for i,t in enumerate(targets) for b in (False,True)])
