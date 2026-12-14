exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for k in ('ref','ref2','dist2','convert','tie'):
 for cmd in ('release','replace','type'):
  f=r/'windows'/f'new-{cmd}-{k}'/'changed-saved.solid'
  recheck('old','back-'+cmd+'-'+k,f,'Union 1')
for p in ['old','new']:
 recheck(p,'planeproj',r/'parts/free.solid',None)
 f=r/'windows'/f'{p}-base-ownstep/base-ownstep.solid'
 with ArcWindow(p,'anotheredge',f) as v:
  t=ready(v)
  steps(v,['Front','Fit','Sketch 1','Edit Sketch','Pick',('pix',1035,470),'Replace Reference',('pix',785,423),fin]);result(v);save(v)
