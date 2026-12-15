from drive import *
def overlap(key,hold):
 f=fixture(key,hold)
 name='overlap-'+key+'-'+hold
 want=str(int((f.y+f.h*1.5) if f.vertical else (f.x+f.w*1.5)))
 with window(name,f.doc):
  ui=select(f)
  base=save('base')
  for i in range(1,4):
   ui=remote('ui')
   if len(fields(ui))!=5:break
   typefield(ui,f.idx,want)
   ui=snapshot('after'+str(i))
   bar=status()
   pose=save('after'+str(i))
   if i==1:frame('after')
   print(name,i,want,values(ui),bar,showpoints(pose),[c for c in base['constraints'] if c not in pose['constraints']],flush=True)
def enter_size(v):
 line=remote('ui','find','path=sketch_size','state=visible')
 node=re.search('#([a-f0-9]+) text_field',line)[1]
 assert remote('ui','type','node='+node,'t='+v,'from=0','to=0').startswith('handled:')
 keypress('ReturnKey')
def drawing(tool):
 name='draw-'+tool.replace(' ','')
 with window(name,None,False):
  press('Sketch Top')
  press(tool)
  click(650,450)
  if tool=='Slot':click(782,450)
  remote('mouse','k=move','x=782','y=384','wait=1')
  text={'Rectangle':'60 x 40','Centre Rectangle':'60 x 40','Circle':'30','Slot':'12','Line':'40 0'}[tool]
  enter_size(text)
  print(name,status(),flush=True)
  if tool=='Line':
   for size in ['20 90','40 180','20 270']:
    enter_size(size)
    print(size,status())
  snapshot('drawn')
  pose=save('drawn')
  print(name,showpoints(pose),pose['constraints'],flush=True)
  press('Pick')
  if tool in ['Slot','Line','Rectangle']:click(705,470 if tool=='Slot' else 450)
  if tool=='Centre Rectangle':click(705,516)
  if tool=='Circle':click(699,450)
  print(name,values(snapshot('picked')),status())
  frame('picked')
if __name__=='__main__':
 for key in ['RU','RV']:
  for hold in ['origin','full','own','held','converted','on']:
   try:overlap(key,hold)
   except Exception: print('FAIL',key,hold,traceback.format_exc())
 for tool in ['Rectangle','Centre Rectangle','Circle','Slot','Line']:
  try:drawing(tool)
  except Exception: print('FAIL',tool,traceback.format_exc())
