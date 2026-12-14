exec((__import__('pathlib').Path(__file__).parent/'cases.py').read_text().rsplit('if __name__',1)[0])
def road(p,act,label):
 if act=='reload':
  with ArcWindow(p,label,parts['tab15']) as v:
   steps(v,['Extrude 1',('field',1,'15')])
   shutil.copyfile(parts['tab500'],v.path)
   v.press('Save');v.wait(lambda t:'button "Reload"' in t or 'Saved ' in t,'external change')
   t=look(v,'disk');step(v,'Reload',2)
   if 'button "Reload"' in v.ui():step(v,'Reload',3)
   v.wait(lambda t:'Opened ' in t,'file reopened')
   prop(v);save(v);print('RELOAD',v.path.read_bytes()==parts['tab500'].read_bytes())
 elif act=='recover':
  with ArcWindow(p,label,parts['tab500']) as v:
   steps(v,['Extrude 1',('field',1,'20')])
   rec=v.dir/'data/recovery'
   def changed(t):
    for dest in rec.glob('*/document.solid'):
     if dest.read_bytes()!=v.path.read_bytes():return True
    return False
   v.wait(changed,'recovery snapshot of depth edit')
   published=next(rec.glob('*/document.solid')).parent
   backup=v.dir/'held-backup';shutil.copytree(published,backup)
   save(v,'edited')
   print('COPY', (backup/'document.solid').read_bytes()==v.path.read_bytes())
  shutil.copytree(backup,rec/'replay')
  with ArcWindow(p,label,parts['tab500']) as v:
   t=v.wait(lambda t:'button "Open Recovered"' in t or 'unreadable' in t,'recovery offered');look(v,'offer')
   step(v,'Open Recovered',2)
   v.wait(lambda t:'ecovered' in bar(t) or 'changed on disk' in t,'recovery opened')
   look(v,'recovered');prop(v)
 elif act=='undo':
  with ArcWindow(p,label,parts['tab500']) as v:
   t=steps(v,['Extrude 1','Delete'])
   btn=re.findall('button "(Delete [^"]+)"',t);print(btn)
   if btn:step(v,btn[0],2)
   step(v,'Undo',3);prop(v,'Extrude 1','undo');save(v,'undo');print('UNDO',parts['tab500'].read_bytes()==v.path.read_bytes())
   step(v,'Redo',4);print('REDO',rows(v.ui()))
   step(v,'Undo',5);prop(v,'Extrude 1','twice')
 elif act=='edit':
  with ArcWindow(p,label,parts['tab500']) as v:
   steps(v,['Extrude 1',('field',1,'20')]);prop(v,'Extrude 1','depth')
   v.edit();v.frame('sketch')
   t=step(v,'Length 1 = 10 mm',3);print('FIELDS',re.findall('text_field =".*?"',t))
   step(v,('field',2,'12'),4)
   step(v,fin,5);prop(v,'Extrude 1','after');save(v)
 elif act=='exit':
  with ArcWindow(p,label,parts['tab500']) as v:
   v.edit();step(v,fin,0);prop(v);save(v);print('EXIT',v.path.read_bytes()==parts['tab500'].read_bytes())
 elif act in ('mirror','pattern','hole','rib','again'):
  with ArcWindow(p,label,parts['plate'] if act in ('hole','rib','again') else parts['tab500']) as v:
   t=steps(v,{'mirror':['Extrude 1','Mirror'],'pattern':['Extrude 1','Linear Pattern'],'hole':['Sketch 1','Hole'],'rib':['Sketch 1','Rib'],'again':['Sketch 1','Extrude']}[act])
   print('CHOICES',rows(t));save(v)
for cell in sys.argv[1:]:
 for p in ['new','old']:
  try:road(p,cell.split('-')[0],'road-'+cell)
  except (AssertionError,IndexError) as e:print('STOP',cell,str(e)[:155],flush=True)
