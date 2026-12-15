from edges import *
doc=json.loads((parts/'draw-Slot/drawn.solid').read_text())
f=SimpleNamespace(bounds=[-6,-6,46,6,0])
for mode in ['cap','axis','driver']:
 with window('slot-'+mode,doc):
  if mode=='cap':
   click(*project(f,46,0))
   print(mode,status())
   press('Dimension')
  if mode=='axis':
   click(*project(f,0,0))
   click(*project(f,0,-14),shift=True)
   snapshot('picked')
   press('Dimension')
  if mode=='driver':
   print(remote('ui','find','role=button','text~=Diameter'))
   desc=re.search('button "(Diameter [^"]+)"',remote('ui'))
   if desc:
    press(desc[1])
    typefield(remote('ui'),1,'16')
  print(mode,status(),fields(snapshot('result')))
  print(showpoints(save('checked')))
