exec((__import__('pathlib').Path(__file__).parent/'cases.py').read_text().rsplit('if __name__',1)[0])
def file(k):return r/'windows'/('old-make-'+k)/('make-'+k+'.solid')
which={'face':'Union 1','cut':'Cut 1','pattern':'Linear Pattern 1'}
for k in sys.argv[1:]:
 try:
  if k in which:
   for p in ['old','new']:recheck(p,k+'root',file(k),which[k])
  elif k=='turn2':execute(k,['Sketch 1','Revolve',('pix',176,130)],'Revolve 1',file('turn'))
  elif k=='mirror2':execute(k,['Extrude 1','Mirror','Right plane'],'Mirror 1',file('mirror'))
  elif k=='path2':execute(k,[right]+circle+[fin,front]+chain(['10 0','0.0000000015 0','15 0'])+[':Escape',fin]+both+['Sweep'],'Sweep 1')
  elif k=='path3':execute(k,['Sketch 1',('shift','Sketch 2'),'Sweep'],'Sweep 1',file('path'),p='new',again=False)
  elif k=='arc':execute(k,[front]+chain(['10 0','5 90','10 180','4.9999999995 270'])+['Arc',(0,0),(-10,10),fin,ex],'Extrude 1')
  elif k=='arc2':execute(k,[front,'Arc',(-10,0),(10,0),(0,20),'Pick',(-10,0),('pix',781,530,True),'Dimension',('snap','dim')],None,again=False)
  elif k=='projection':execute(k,face+[('snap','face')]+chain(pt=(-90,0))+[fin,ex],'Union 1')
  elif k=='loose':execute(k,choice('straight')[0],'Extrude 1',p='new')
  elif k=='sloft':execute(k,[front]+chain(tiny)+[fin,front]+circle+[fin,('field',3,'20')]+both+['Loft'],'Loft 1',p='new')
  elif k=='mcut':execute(k,['Cut 1','Mirror','Right plane'],'Mirror 1',file('cut'))
  elif k=='pcut':execute(k,['Cut 1','Linear Pattern'],'Linear Pattern 1',file('cut'))
 except (AssertionError,IndexError) as e:print('STOP',k,str(e)[:250],flush=True)
