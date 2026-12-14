exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for k in sys.argv[1:]:
 if k=='draw':
  for name,ops in [('ref',chain(pt=('pix',425,687))),('ref2',chain(pt=('pix',425,508))),('tied',chain(['0.0000000005 0','10 0','5 90','10.0000000005 180','5 270'],('pix',425,687)))]:
   f=execute(name,face+ops+[fin,ex],'Union 1',again=False)
   print('OWN',name,f.read_bytes()==oldfile(name).read_bytes())
  continue
 for p in ('old','new'):
  if k in ('tab500','tab15','notch6'):
   recheck(p,k,parts[k],'Extrude 1');continue
  srcfile=a/'b6/distance-to-edge.solid' if k in ('dist','narrow') else file(k)
  with ArcWindow(p,'replay-'+k,srcfile) as v:
   print('OPEN',k,p,treerows(ready(v)),bar(v.ui()))
   t=steps(v,['Box 1',('field',1,'10' if k=='narrow' else '50'),'Front','Fit','save'])
   t=steps(v,[newpick(t,'Sketch 1'),'Edit Sketch','Pick'],'e')
   if k in ['ref','tied','ref2']:
    t=step(v,('pix',446,518 if k=='ref2' else 647),'p3');print('POINT',k,p,selected(t),flush=True)
   x,y={'dist':(1033,470),'narrow':(1055,480),'ref2':(446,545)}.get(k,(446,504))
   t=steps(v,[('pix',x,y),'Release Reference',fin],'z')
   result(v);save(v)
   sk=json.loads(v.path.read_text())['items'][1]['sketch']
   print('ANSWER',p,k,sk.get('part_curves'),sk['points'][:5],flush=True)
