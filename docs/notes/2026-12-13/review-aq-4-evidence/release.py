exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
for k in ['point','edge']:
 for p in ['old','new']:
  with ArcWindow(p,'rel-'+k,file('ref')) as v:
   t=steps(v,['Box 1',('field',1,'50'),'Front','Fit'])
   s='Sketch 1 (failed)' if 'button "Sketch 1 (failed)"' in t else 'Sketch 1'
   x,y=(470,664) if p=='new' else (446,647)
   steps(v,[s,'Edit Sketch','Pick',('pix',x,y if k=='point' else 504),'Release Reference',fin,'Union 1'],'op')
   save(v)
   sk=json.loads(v.path.read_text())['items'][1]['sketch']
   print('STORED',p,k,sk.get('part_curves'),sk['points'][:4])
