from extra import *
from straywin import inspect
for case in ['Plane','Sketch']:
 for tree in ['head','main']:
  src=E/'drawings'/(case+'-extra-out.solid')
  inspect(src,'bad-'+case+'-'+tree,tree=='main')
for tree in ['head','main']:
 with win(E/'extra-head-Sketch/saved.solid','lost-'+tree,tree=='main') as w:
  w.focus('Sketch 2','sketch');w.focus('Extrude 2','part');z=w.write('resave')
  print('AFTER',tree,'haspick',b'pick_names' in z.read_bytes(),'attachment',b'attachment' in z.read_bytes())
