exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
def inspect(v,k):
 t=ready(v);look(v,k)
 print('OUTCOME',k,rows(t),info(t),flush=True)
def tap(v,a,b):return ('pix',round(483+34.2*a),round(615-34.2*b))
for k in sys.argv[1:]:
 for p in (['new','old'] if k.startswith('rep') or k.startswith('type') else ['new']):
  try:
   if k.startswith('rep'):
    sk=file('ref') if k!='repplain' else file('face')
    with ArcWindow(p,'fit-'+k,sk) as v:
     t=ready(v);s='Sketch 1 (failed)' if 'button "Sketch 1 (failed)"' in t else 'Sketch 1'
     steps(v,[s,'Right','Fit','Use Pick',('snap','pick'),('pix',825,490)])
     v.wait(lambda t:'Finding' not in bar(t),'support pick completed');inspect(v,'repick')
     if 'button "Union 1"' in v.ui():step(v,'Union 1',6)
     inspect(v,'end');save(v);print('SAME',sk.read_bytes()==v.path.read_bytes())
   elif k.startswith('type'):
    execute(k,['Sketch 1','Edit Sketch',k=='type1' and 'Length 6 = 3 mm' or 'Length 2 = 2 mm',('field',2,'4'),fin],'Extrude 1',parts['tab500'],p,False)
   else:
    with ArcWindow(p,'fit-'+k,parts['tab500']) as v:
     v.edit()
     if k in ['widen','erase','join']:
      steps(v,['Length 4 = 0 mm',('field',2,'1'),'Pick',('snap','widen')],'w')
     ops={'direct':[tap(v,15,2),'Delete'],'flat':[tap(v,12,2),'Delete',tap(v,12,2),'Delete',tap(v,15,2),'Delete'],'widen':[tap(v,15,2.5),'Delete'],'erase':[tap(v,15,2.5),'Delete',tap(v,12,2),'Delete',tap(v,12,3),'Delete','Line',tap(v,10,2),tap(v,10,3)],'join':[tap(v,15,2.5),'Delete','Line',tap(v,15,2),tap(v,15,3)]}[k]
     for i,op in enumerate(ops):
      t=step(v,op,i)
      if op=='Delete' or i==len(ops)-1:
       save(v,f'part{i}');inspect(v,f'view{i}')
     v.frame('end')
     if k in ['erase','join']:
      steps(v,['Length 1 = 10 mm',('field',2,'12')],'l')
     step(v,fin,'finish');inspect(v,'finish2')
     if 'button "Extrude 1"' in v.ui():prop(v)
     save(v)
  except (AssertionError,IndexError) as e:print('STOP',p,k,str(e)[:130],flush=True)
