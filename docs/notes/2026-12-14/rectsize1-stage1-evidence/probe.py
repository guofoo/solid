from window import *
doc=json.loads((parts/'first/input.solid').read_text())
with window('second',doc):
 click(516,581)
 ui=snapshot('picked')
 print(fields(ui),status())
 if len(fields(ui))==5:
  typefield(ui,3,60)
  print(fields(snapshot('after')),status())
  press('Save')
  print(remote('ui','find','role=window'),status())
  print(save('saved')['points'])
  press('Dimension')
  print(status(),fields(snapshot('dim')))
  typefield(remote('ui'),2 if len(fields(remote('ui')))==3 else 1,60)
  print(status(),fields(snapshot('dim60')))
  print(save('dim60')['points'])
  keypress('Delete')
  print(status(),fields(snapshot('removed')))
