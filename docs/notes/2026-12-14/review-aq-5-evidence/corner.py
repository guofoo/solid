exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for k in ():
 for cmd in ('release','replace','type'):
  f=r/'windows'/f'new-{cmd}-{k}'/'changed-saved.solid'
  recheck('old','back-'+cmd+'-'+k,f,'Union 1')
for p in ['old','new']:
 f=r/'windows'/f'{p}-base-ownstep/base-ownstep.solid'
 with ArcWindow(p,'anothercorner',f) as v:
  t=ready(v)
  steps(v,['Front','Fit','Sketch 1','Edit Sketch','Pick',('pix',1035,470),'Replace Reference',('pix',1035,422),fin]);result(v);save(v)
