from roads import *
def underside(lab,src,before=False,tree=False):
 with win(src,lab,tree) as w:
  if before:
   w.focus('Box 1','stock');w.press('Mirror');w.stable();w.show('mirror');print(w.names)
   return
  w.press('Select','Bottom','Fit');w.read();x,y,b,h=next(n['bounds'] for n in w.n if n['role']=='canvas')
  w.xy(x+b*.5,y+h*.5);w.stable();w.show('top')
  w.press('Sketch on Face');w.stable();w.show('drawing');print('DRAWING',w.names,[t for t in w.txt if 'Sketch on' in t])
  if not any(n.startswith('Sketch 1') for n in w.names):return
  w.press('Circle');w.read();x,y,b,h=next(n['bounds'] for n in w.n if n['role']=='canvas')
  for a in [0,25]:w.xy(x+b*.5+a,y+h*.5)
  w.key('Escape');w.stable();w.show('drew')
  if 'Finish Sketch' in w.names:w.press('Finish Sketch')
  elif 'Finish' in w.names:w.press('Finish')
  w.stable();w.show('finished');print(w.names)
  w.focus('Sketch 1','support');w.write('before')
  w.press('Mirror 1','Remove Feature');w.focus('Sketch 1','lost')
  print('SUPPORT',w.label,[t for t in w.txt if 'Sketch on' in t]);w.write('removed')
  change(w,'Box 1','Base');w.focus('Sketch 1','renamed');print('HEADING',w.label,[t for t in w.txt if 'Sketch on' in t]);z=w.write('saved')
 checkback(z,lab,'Sketch 1',tree)
from reversefocus import focus
def fixed(w,name='Sketch 1'):
 w.wait('failed sketch',lambda:name+' (failed)' in w.names)
 focus(w,'fixed',name)
def verify(lab,src,tree,name='Sketch 1'):
 with win(src,lab,codes[tree]) as w:
  fixed(w,name);v=w.write('again');print('SAME',lab,src.read_bytes()==v.read_bytes())
def flip():
 with win(E/'made-stock/box.solid','below-stock') as w:
  change_y(w)
  w.press('Mirror','Top plane');w.stable();w.focus('Mirror 1','pattern');z=w.write('ready')
 underside('below',z)
def change_y(w):
 w.focus('Box 1','stock');getfield(w,'pos_y','40');w.focus('Box 1','shifted')
def hand(side,tree):
 lab=side+'-handoff-'+tree
 src=E/side/'removed.solid'
 with win(src,lab,codes[tree]) as w:
  fixed(w);v=w.write('unchanged')
 verify(lab+'-home',v,'head')
def run():
 try:flip()
 except Exception:traceback.print_exc()
 for tree in ['main','tag']:
  for side in ['made','below']:
   try:hand(side,tree)
   except Exception:traceback.print_exc()
  for name,src in [('native',E/('made-'+tree)/'lost.solid'),('back',E/('made-'+tree+'-older')/'saved.solid')]:
   for build in ['head',tree]:
    try:verify('recheck-'+tree+'-'+name+'-'+build,src,build,'Drawing' if name=='back' else 'Sketch 1')
    except Exception:traceback.print_exc()
run()
