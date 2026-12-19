from drive import *
import hfollow as h
def closing(width,fixture,mode):
 name='h'+str(width)+fixture+mode
 with window(name,fixture,width) as w:
  if mode=='long':
   w.row('Part 1');w.type_field('name','The housing that holds the long bearing on the left side');w.quiet();w.key('Escape');w.quiet()
  if mode!='pattern':w.toggle_part('Part 1' if mode!='long' else 'The housing that holds the long bearing on the left side');w.quiet()
  if mode!='one':w.toggle_part('Part 2');w.quiet()
  if mode=='pattern':w.row('Linear Pattern 1')
  elif mode!='both':w.press('Fillet');w.quiet()
  w.snap('start')
  s=[];seen=' '.join(h.follow(w,s))
  print(name,*s,'reached',[(k,v in seen) for k,v in h.PIECES.items()],sep='\n',flush=True)
def measure(src):
 with window('measure-'+src,TURN if src=='turned' else 'import' if src=='import' else R/'built/made.solid') as w:
  w.press('Fit');w.quiet()
  for row in [n['name'] for n in w.buttons() if 'object_list' in n['path']]:
   w.row(row);w.snap(row)
  for j,(a,b) in enumerate([((600,420),(700,460)),((600,370),(650,480)),((550,420),(800,420)),((620,390),(695,330)),((500,440),(560,330)),((620,350),(620,520)),((415,410),(615,420)),((740,465),(690,440))]):
   w.key('Escape');w.press('Measure');w.quiet();w.click(*a);w.quiet();w.click(*b);w.snap(str(j))
   bad=r.scan(w.dump(False))
   if bad:print('flagged',bad)
def untouched():
 with window('untouched',R/'built/made.solid') as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Fit');w.quiet();w.snap('initial');w.frame('initial')
  for x,y in [(650,420),(630,420),(600,400),(650,400),(700,480)]:
   w.click(x,y);d=w.snap(str(x)+'-'+str(y))
   if len(d)>3:break
  print('tools',[(n['name'],n['bounds']) for n in w.buttons() if 'property_scroll' in n['path']])
if __name__=='__main__':batch([(closing,(width,fixture,mode)) for width in (483,600,760,1000,1320) for fixture,mode in [('P6U','both'),('P6U','one'),('P6U','pattern'),('P12U','tool'),('P12U','both')]]+[(closing,(483,'P6U','long')),(closing,(760,'P6U','long'))]+[(measure,(src,)) for src in ('turned','import','built')]+[(untouched,())])
