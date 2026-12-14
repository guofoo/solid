exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
for k in ['undo','control']:
 if k=='control':w=r/'private'
 with ArcWindow('new','rel-'+k,file('ref')) as v:
  t=steps(v,['Box 1',('field',1,'50'),'Front','Fit'])
  s='Sketch 1 (failed)' if 'button "Sketch 1 (failed)"' in t else 'Sketch 1'
  x=470 if 'failed' in s else 446
  steps(v,[s,'Edit Sketch','Pick',('pix',x,504),'Release Reference'],'op')
  if k=='undo':steps(v,['save','Undo','save','Redo','save'],'undo')
  steps(v,[fin,'Union 1'],'fin')
  save(v)
  for f in sorted(v.dir.glob('*-saved.solid')):
   sk=json.loads(f.read_text())['items'][1]['sketch']
   print('SAVED',f.name,sk.get('part_curves'),sk['points'][2],f.read_bytes()==(r/'windows/old-rel-edge/rel-edge.solid').read_bytes(),f.read_bytes()==(r/'windows/new-refmove/refmove.solid').read_bytes())
