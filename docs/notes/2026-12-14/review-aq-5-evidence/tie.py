exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for k in sys.argv[1:]:
 try:
  ops=['Front','Fit','Sketch 2','Edit Sketch']
  if k=='tie':ops+=['Centreline',('pix',999,430),('pix',860,445),':Escape','Pick',('pix',998,511),('pix',1030,474,True),'Tangent',('snap','tangent'),fin]
  if k=='tie2':ops+=['Pick',('pix',998,564),('pix',999,430,True),'Dimension',('snap','distance')]
  if k=='tie3':ops+=['Centreline',('pix',999,430),('pix',860,445),':Escape','Pick',('pix',998,511),'Tangent',('pix',1030,474),fin]
  execute(k,ops,'Union 1',file('tng'),again=False)
 except (AssertionError,IndexError) as e: print('STOP',k,str(e)[:110],flush=True)
