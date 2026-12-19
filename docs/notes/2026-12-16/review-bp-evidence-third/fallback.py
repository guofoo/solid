from extra import *
for tree in sys.argv[1:]:
 for key in ['grid','empty','live','missing','second']:
  control={'head':False,'main':True,'tag':'tag'}[tree]
  lab='fb-'+tree+'-'+key
  try:
   if key=='grid':src=E.parent/'legacy/saved.solid'
   elif key=='empty':src=E/'key2-empty.solid'
   elif key=='second':src=Path(os.environ['PREV'])/'side-double/one.solid'
   else:
    d=data(E/'rename/before.solid')
    if key=='live':
     pick=d['items'][-1]['pick_names'][0]
     pick.update(removed_owners=[[4,'old mirror']],removed_repeats=[[4,'old mirror','mirror']])
    else:d['items'][-1]['pick_names'][0]['removed_repeats']=[]
    src=make(lab+'-input',d)
   with win(src,lab,control) as w:
    w.focus('Chamfer 1','start')
    if key=='empty':getfield(w,'name','Bevel')
    if key in ['live','missing','second']:
     w.focus('Linear Pattern 1','row');getfield(w,'name','West');w.press('West','Remove Feature');w.stable();w.show('after')
     w.focus('Chamfer 1','gone')
    z=w.write('saved'); print('SAVED',lab,data(z)['items'][-1].get('pick_names'))
   checkback(z,lab,'Bevel' if key=='empty' else 'Chamfer 1',control)
  except Exception:traceback.print_exc()
