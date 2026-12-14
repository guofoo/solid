exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for k in sys.argv[1:]:
 try:
  ops=['Front','Fit','Sketch 2','Edit Sketch']
  if k=='hold':ops+=['Centreline',('pix',1009,419),('pix',860,445),':Escape','Pick',('pix',1007,530),('pix',1042,466,True),'Tangent',('snap','tangent'),fin]
  if k=='hold2':ops+=['Pick',('pix',1007,562),('pix',1009,419,True),'Dimension',('snap','distance')]
  if k=='hold3':ops+=['Centreline',('pix',1009,419),('pix',860,445),':Escape','Pick',('pix',1007,530),'Tangent',('pix',1042,466),fin]
  execute(k,ops,'Union 1',file('tng'),again=False)
 except (AssertionError,IndexError) as e: print('STOP',k,str(e)[:110],flush=True)
