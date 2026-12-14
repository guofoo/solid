exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
f=r/'windows'/'old-base-tie'/'base-tie.solid'
for p in ['old','new']:
 with ArcWindow(p,'arcrel',f) as v:
  t=ready(v);t=steps(v,['Front','Fit',newpick(t,'Sketch 2'),'Edit Sketch','Pick',('pix',1030,474),'Release Reference',fin])
  result(v);save(v)
  print('PERSIST',p,json.loads(v.path.read_text())['items'][2]['sketch']['points'][:2],flush=True)
  out=v.path
 for other in ['old','new']:recheck(other,'arcrel-from-'+p,out,'Union 1')
