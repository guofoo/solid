exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
mir=['10 180','2 90','5 180','0.0000000005 90','5 0','2.9999999995 90','10 0','5 270']
for k in sys.argv[1:]:
 try:
  ops=['Front','Fit','Sketch 2','Edit Sketch','Pick']
  if k=='proj':ops+=[('pix',1009,419),'Convert',('snap','proj')]
  if k=='tng':ops+=chain(mir,('pix',1023,570))+['Pick',('pix',1023,530),('pix',1009,419,True),'Tangent',('snap','tng'),fin,ex]
  if k=='proj2':ops+=[('pix',1009,419),'Convert','Construction']+chain(mir,('pix',1023,570))+['Pick',('pix',1023,530),('pix',1009,419,True),'Tangent',('snap','tng'),fin,ex]
  if k=='base1':ops=['Sketch 1','Edit Sketch','Diameter 1 = 20 mm']
  if k=='dist2':ops=face+chain()+['Length 3 = 5 mm','Delete','Length 5 = 5 mm','Delete','Pick',('pix',976,499),('pix',1055,512,True),'Dimension',fin,ex]
  execute(k,ops,'Union 1',None if k=='dist2' else file('slotbase'),again=False)
 except (AssertionError,IndexError) as e: print('STOP',k,str(e)[:110],flush=True)
