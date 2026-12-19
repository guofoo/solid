from edit7 import *
for t in ['head','main']:
 safely(one,'legacy',t,fourth/'legacy/before.solid','Chamfer 1','Linear Pattern 1')
 for k,title in [('mark','Rails (owner removed) East'),('entire','(owner removed)')]:
  with win(fourth/'rename/before.solid',k+'-'+t,t=='main') as w:
   change(w,'Linear Pattern 1',title)
   check(w,'Chamfer 1','input')
   w.press(title,'Remove Feature')
   z=check(w,'Chamfer 1','removed',True)
  with win(z,k+'-'+t+'-cold',t=='main') as w:check(w,'Chamfer 1','cold',True)
for t in ['main','tag']:safely(older,'legacy',E/'legacy-head/removed.solid','Chamfer 1',t)
p=data(E/'side-double-head/both.solid')
n=p['items'][-1]['pick_names'][0]['removed_repeats'];n.insert(0,[4])
safely(bad,'mixed',make('mixed',p))
