exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
for p in ['old','new']:
 for k,inp,ops in [('step-size',file('straight'),['Sketch 1','Edit Sketch','Length 1 = 10 mm',('field',2,'12'),fin,'Extrude 1']),('fresh-ref',r/'windows/old-refmove/refmove.solid',['Front','Fit']),('from-projection',file('ref'),['Box 1',('field',1,'50'),'Front','Fit'])]:
  with ArcWindow(p,k,inp) as v:
   t=steps(v,ops)
   if k!='step-size':
    s='Sketch 1 (failed)' if 'button "Sketch 1 (failed)"' in t else 'Sketch 1'
    t=steps(v,[s,'Edit Sketch','Pick',('pix',470,664) if p=='new' else ('pix',446,647)],'sel')
    print('PICK',[a for a in t.splitlines() if 'Point 3 at' in a])
    if k=='from-projection':steps(v,['Length 4 = 0 mm',('field',2,'1')],'len')
    t=steps(v,[fin,'Union 1'],'finish')
   save(v)
   print(k,p,inp.read_bytes()==v.path.read_bytes())
