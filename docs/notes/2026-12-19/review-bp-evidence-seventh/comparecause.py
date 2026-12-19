from read7 import *
for base in ['cause','repeat-low']:
 for t in ['head','main']:
  with win(E/(base+'-head')/'before.solid','check-'+base+'-'+t,t=='main') as w:
   w.press('Mirror 1','Remove Feature');check(w,'Chamfer 1','gone',True)
   w.focus('Hole 1','source');field(w,'param0','100')
   for k in ['first','Undo','Redo']:
    if k!='first':w.press(k)
    w.wait('hole state '+k,lambda:'Hole 1'+(' (failed)' if k!='Undo' else '') in w.names)
    z=check(w,'Chamfer 1',k,True)
  with win(z,'cold-'+base+'-'+t,t=='main') as w:check(w,'Chamfer 1','cold',True)
  with win(E/(base+'-head')/'failed.solid','same-'+base+'-'+t,t=='main') as w:check(w,'Chamfer 1','cold',True)
