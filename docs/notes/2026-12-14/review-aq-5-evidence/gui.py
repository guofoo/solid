exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
draw=face+chain(['10 0','5 0','5 90','15 180','5 270'])
for k in sys.argv[1:]:
 try:
  if k=='initial':ops=draw+['Pick',('snap','pts')]
  if k=='dimension':ops=draw+['Length 2 = 5 mm','Delete','Pick',('pix',976,451),('pix',1055,512,True),'Dimension',('snap','dim')]
  if k=='slotbase':ops=[front,'Slot',(-10,0),(10,0),'#20',fin,ex,'Front','Fit',('pix',725,510),'Sketch on Face','Pick',('snap','face')]
  if k=='convert':ops=face+['Pick',('pix',425,520),'Convert','Line',('pix',425,687)]+['#'+x for x in ['10 0','2 90','5 0','0.0000000005 90','5 180','17.9999999995 90','10 180']]+[':Escape',fin,ex]
  if k=='cut':ops=face+['Pick',('pix',425,520),'Convert','Line',('pix',425,687)]+['#'+x for x in ['10 0','2 90','5 0','0.0000000005 90','5 180','17.9999999995 90']]+[('pix',425,373),fin,ex]
  execute(k,ops,None,again=False)
 except (AssertionError,IndexError) as e:print('STOP',k,str(e)[:130])
