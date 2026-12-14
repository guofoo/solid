exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
def panel(t):return [l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and re.search(r' 1263,\d+ ',l)]
def note(t):return next((l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and re.search(r' \d+,9[0-7]\d ',l) and ' 11,9' not in l and 'Drag: orbit' not in l),'')
def idle(t):return '3D view' in t and bar(t) and not bar(t).startswith('Opening') and not any(s in t for s in ['Solving sketch','checking exact geometry','(checking)','Checking support edges','Building ','Updating','Rechecking','Inspecting sketch'])
def one(p,k,f):
 with ArcWindow(p,'table-'+k,f) as v:
  t=v.wait(lambda t:idle(t) and (treerows(t) or 'Nothing selected' in t),'document open')
  rec=dict(side=p,name=k,open=[treerows(t),bar(t)],sketches={})
  def write(q,t):
   (v.dir/(q+'.txt')).write_text(t)
  write('opened',t)
  body=next((s for s in treerows(t) if not s.startswith(('Part ','Sketch ','Plane'))),None)
  if body:
   v.press(body);t=v.wait(lambda t:idle(t) and ('mm3' in t or 'unavailable' in t or '(failed)' in t),'final root result')
   rec['root']=[bar(t),info(t)]
  for name in [s for s in treerows(t) if s.startswith('Sketch ')]:
   if name not in treerows(v.ui()):continue
   v.press(name);t=v.wait(lambda t:idle(t) and ('Selected' in bar(t) or 'fail' in bar(t)),'selected sketch')
   write(name,t)
   z=dict(select=[bar(t),panel(t)])
   v.press('Edit Sketch');t=v.wait(lambda t:idle(t) and 'button "Finish Sketch"' in t,'edit')
   z['editor']=[bar(t),panel(t)]
   write(name+'edit',t)
   v.press(fin);t=v.wait(lambda t:idle(t) and 'button "Finish Sketch"' not in t,'left editor')
   write(name+'fin',t);z['finish']=[bar(t),note(t),treerows(t)]
   if p=='new' and 'Extrude will refuse this sketch' in bar(t)+note(t):
    before=treerows(t);v.press('Extrude');t=v.wait(idle,'press')
    z['press']=[bar(t),before==treerows(t)]
   rec['sketches'][name]=z
  rec['same']=v.path.read_bytes()==f.read_bytes()
  return rec
out=r/'shown.jsonl'
done={(x['name'],x['side']) for x in map(json.loads,out.read_text().splitlines())} if out.exists() else set()
for sub in ['shown-as-tag','builds-as-tag']:
 for srcfile in sorted((w/'crates/model/tests'/sub).glob('*.solid')):
  k=srcfile.stem
  f=oldfile(k) if sub=='shown-as-tag' else srcfile
  if k in ['rel-edge','refmove']:f=o/'windows'/('old-'+k)/(k+'.solid')
  if k in ['ref','ref2','tied']:f=file(k)
  if not f.exists():print('NOSOURCE',f);f=srcfile
  print('COMPARE',k,srcfile.read_bytes()==f.read_bytes(),flush=True)
  for p in ['old','new']:
   if (k,p) in done:continue
   rec=one(p,k,f)
   with out.open('a') as s:s.write(json.dumps(rec)+'\n')
