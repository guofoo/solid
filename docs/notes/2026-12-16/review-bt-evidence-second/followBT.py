from lastBT import *
import hfollow as h
import ast
def notices(name,fixture,width,hide,start,rename):
 with window('closing'+name,fixture) as w:
  w.row('Linear Pattern 1')
  r.until(lambda:'lands off the part' in str(w.nodes()),'pattern notice before hiding')
  w.key('Escape');w.quiet()
  if rename:
   w.row(rename[0]);w.type_field('name',rename[1]);w.quiet();w.key('Escape');w.quiet()
  w.resize(width);w.quiet()
  for part_name in hide:w.toggle_part(part_name);w.quiet()
  if start=='tool':w.press('Fillet');w.quiet()
  elif start:w.row(start)
  w.snap('start');s=[];before=w.status();seen=' '.join(h.follow(w,s))
  print('CLOSING',name,fixture,width,'reached',all(v in seen for k,v in h.PIECES.items() if k!='union' or fixture!='P12'),before,flush=True)
  print(*s,sep='\n')
def nested(width,first):
 with window('settlednested'+str(width)+str(first),'a-done',width) as w:
  w.toggle_part('Part 1');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Extrude 1')
  if not first:w.press('Sketch on Face')
  w.snap('refusal');w.toggle_part('Part 1');w.snap('step')
  r.until(lambda:'3 of 3 cut' in str(w.nodes()),'pattern built after show')
  w.press('Sketch on Face');w.snap('again')
  if width==483:w.resize(1320);w.quiet()
  w.press('Top');w.press('Fit');w.quiet();w.frame('spot')
  for x,y in [(-35,-80),(-15,-55),(0,-60),(-20,-100),(-40,60),(0,115),(70,-49),(75,35),(-32,25),(-58,-35)]:
   mid(w,x,y)
   if opened(w):break
  w.snap('end');print('NESTED',width,first,opened(w),w.status())
def curved(width,first):
 d=json.loads(part('badplane').read_bytes());cyl=json.loads(part('cylinder').read_bytes())['items'][0]
 cyl.update(id=15,position=[20,32.5,100],shape={'type':'cylinder','radius':20,'height':60})
 d['items'].append(cyl);d['next_id']=16
 path=R/'curved.solid';path.write_text(json.dumps(d))
 with window('curved'+str(width)+str(first),path,width) as w:
  w.row('Plane 1');r.until(lambda:'Curve 999' in str(w.nodes()),'bad reference before picking');w.key('Escape');w.quiet()
  if first:w.press('Sketch on Face')
  w.row('Plane 1')
  if not first:w.press('Sketch on Face')
  w.snap('obstacle');w.key('Escape');w.row('Plane 1');w.press('Use Pick')
  if width==483:w.resize(1320)
  w.front();w.frame('before');mid(w);w.snap('attempt');bad=w.status()
  w.key('Escape');w.toggle_part('Part 2');w.quiet();w.row('Plane 1');w.press('Use Pick');w.front();mid(w);w.snap('second');nextpick=w.status()
  if 'Updated Plane' in nextpick:
   w.save('fixed');w.key('Escape');w.row('Plane 1');w.press('Sketch on Face');w.snap('end')
  print('CURVED',width,first,bad,nextpick,opened(w))
if __name__=='__main__':
 inputs=ast.literal_eval((R/'hfollow.py').read_text().split('cases = ')[1].split('    only =')[0].strip())
 batch([(notices,x) for x in inputs]+[(f,(width,b))for f in [nested,curved] for width in [1320,760,483] for b in [False,True]])
