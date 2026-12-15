from edges import *
def testloss(key,hold):
 drawn=hold=='drawn'
 f=fixture(key,'full' if drawn else hold)
 want=str(int(f.y+f.h*1.5 if f.vertical else f.x+f.w*1.5))
 name='loss-'+key+'-'+hold
 with window(name,None if drawn else f.doc,not drawn):
  if drawn:
   press('Sketch Top')
   press('Rectangle')
   click(650,450)
   remote('mouse','k=move','x=782','y=384','wait=1')
   enter_size('40 x 20')
   press('Pick')
   click(*( (782,416) if f.vertical else (705,450)))
   ui=snapshot('pick')
  else:ui=select(f)
  assert len(fields(ui))==5,fields(ui)
  before=read(ui)
  base=save('base')
  if drawn:frame('before')
  entries=[]
  for i in range(1,4):
   typefield(remote('ui'),f.idx,want)
   ui=snapshot('after'+str(i))
   bar=status()
   if len(fields(ui))<5:
    pos=(f.x+13,f.y+f.h) if f.vertical else (f.x+f.w,f.y+7)
    if drawn:click(650+3.29*pos[0],450-3.29*pos[1])
    else:click(*project(f,*pos))
    ui=snapshot('repick')
   assert len(fields(ui))==5,(fields(ui),status())
   pose=save('after'+str(i))
   if i==1:frame('after')
   pts=coords(pose)
   curves={c['id']:c for c in pose['curves']}
   vertices=[pts[curves[n]['a']] for n in pose['outlines'][0]['curves']]
   filecenter=sum(p[int(f.vertical)] for p in vertices)/4
   assert float(values(ui)[f.idx-1])==filecenter==float(want)
   entries.append(dict(panel=values(ui),bar=bar,file=filecenter,removed=[c for c in base['constraints'] if c not in pose['constraints']]))
  print(name,before['panel'],want,entries[0],flush=True)
  if drawn:
   press('Undo')
   snapshot('undo')
   undo=save('undo')
   print('Undo',coords(undo)==coords(base),base['constraints']==undo['constraints'])
  (parts/name/'loss.json').write_text(json.dumps(dict(before=before,want=want,entries=entries),indent=2))
for hold in ['drawn','origin','full','own','held','converted','on']:
 for key in ['RU','RV']:
  try:testloss(key,hold)
  except Exception:print('FAIL',key,hold,traceback.format_exc())
