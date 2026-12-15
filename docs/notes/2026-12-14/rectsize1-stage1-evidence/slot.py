from edges import *
def slotcase(what):
 doc=json.loads((parts/'draw-Slot/drawn.solid').read_text())
 f=SimpleNamespace(bounds=[-6,-6,46,6,0])
 with window('slot'+what,doc):
  click(*project(f,15,-6))
  ui=snapshot('selected')
  assert 'Corners' in ui,fields(ui)
  base=save('base')
  print(remote('ui','find','path=param0','json=1'))

  old='0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6'
  for i in range(1,4):
   node=fields(remote('ui'))[1][0]
   want={'width':'0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8','length':'0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6','shift':'10,-6; 50,-6; 56,0 ~ 50,6; 10,6; 4,0 ~ 10,-6'}[what]
   answer=remote('ui','type','node='+node,'t='+want,'from=0','to='+str(len(old)),required=False)
   print(answer)
   keypress('ReturnKey')
   ui=snapshot('after'+str(i))
   print(what,values(ui),status())
   print(remote('ui','find','path=param0','json=1'))
   pose=save('after'+str(i))
   print(showpoints(pose),pose['constraints']==base['constraints'])
   if what=='length':old=want
   if what=='shift':old='0,-6; 50,-6; 56,0 ~ 50,6; 0,6; -6,0 ~ 0,-6'
for what in sys.argv[1:]:
 try:slotcase(what)
 except Exception:print(traceback.format_exc())
