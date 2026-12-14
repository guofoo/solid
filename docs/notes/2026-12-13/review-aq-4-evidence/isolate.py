exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
w=r/'private'
for p in ('new',):
 with ArcWindow(p,'isolate',file('ref')) as v:
  t=ready(v)
  s='Sketch 1 (failed)' if 'button "Sketch 1 (failed)"' in t else 'Sketch 1'
  steps(v,['Box 1',('field',1,'50'),'Union 1','Front','Fit',('snap','made'),s,'Edit Sketch','Pick',('snap','edit')])
  for i,(x,y) in enumerate(([(470,664),(470,598),(402,664),(605,598),(470,395)] if False else [(446,647),(446,589),(563,589),(446,413)])):
   t=step(v,('pix',x,y),'pick'+str(i))
   print('PICK',p,[l.strip()[:150] for l in t.splitlines() if 'Point ' in l and 'static_text' in l or 'text_field =' in l][:8])
   if i==1:v.frame('coord')
  step(v,fin,'fin');step(v,'Union 1','root');save(v)
