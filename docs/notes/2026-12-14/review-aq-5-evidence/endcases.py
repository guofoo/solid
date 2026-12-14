exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for p in ('old','new'):
 f=r/'windows'/f'{p}-base-ownstep/base-ownstep.solid'
 with ArcWindow(p,'cornerverify',f) as v:
  t=ready(v);steps(v,['Front','Fit','Sketch 1','Edit Sketch','Pick',('pix',1035,470),'Replace Reference',('pix',1035,422),fin])
  result(v);save(v,'changed')
  if f.read_bytes()!=v.path.read_bytes():
   step(v,'Undo','undo');save(v)
  print('RESTORED',p,f.read_bytes()==v.path.read_bytes())
 for q in ('old','new'):
  recheck(q,'cornerread-'+p,v.dir/'changed-saved.solid','Union 1')
for p in ('old','new'):
 for n in ['round-x2','round-x5']:
  with ArcWindow(p,'test-'+n,r/f'parts/{n}.solid') as v:
   t=ready(v);print('ROUND',p,n,treerows(t),bar(t));result(v)
