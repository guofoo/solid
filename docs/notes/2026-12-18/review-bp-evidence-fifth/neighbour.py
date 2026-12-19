from roads import *
for i in [0,1]:
 d=data(fourth/'head-rec-pair-input.solid')
 first,second=d['items'][-1]['pick_names']
 mirror=first['removed_repeats'][1]
 if i==0:
  second['removed_repeats'] += [mirror,4]
 else:
  first['removed_repeats'].insert(0,4)
 lab='pair-'+str(i)
 src=make(lab+'-in',d)
 with win(src,lab) as w:
  w.focus(ch,'diagnostic');z=write_end(w,'saved')
 checkback(z,lab,ch)
for tree in ['main','tag']:
 lab='freeze-'+tree
 with win(E/'prior-main-edge/saved.solid',lab,codes[tree]) as w:
  w.focus(ch,'was');change(w,'Ports','New ports');w.focus(ch,'changed');z=write_end(w,'saved')
 with win(z,lab+'-return') as w:
  w.focus(ch,'back');change(w,'Base plate','Frame');w.focus(ch,'changed');write_end(w,'saved')
