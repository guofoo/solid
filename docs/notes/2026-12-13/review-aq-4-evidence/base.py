from pathlib import Path
r=Path(__file__).parent
exec((r/'tab.py').read_text().rsplit("if __name__",1)[0].replace("r.parent/'blank.solid'",'None').replace("v.edit();v.press('Line')","v.press('Sketch Front');v.press('Line')"))
third=Path(os.environ['T'])
parts={k:third/'windows'/('old-'+n)/(n+'.solid') for k,n in [('tab500','fromblank5'),('tab15','tab'),('notch6','notch'),('neck','fromblank8')]}
parts.update(f1c=src('f1c'),thin=u/'windows/old-flat0/flat0.solid',plate=third/'windows/old-fromblank5/sketch.solid')
five=['10 0','2 90','5 0','0.0000000005 90','5 180','2.9999999995 90','10 180','5 270']
def bar(t):return next((x.split('"')[1] for x in t.splitlines() if '11,949 ' in x),'')
def look(v,name='state',details=False):
 t=v.wait(lambda t:'Solving sketch' not in t and '11,949 ' in t,'loaded '+name)
 (v.dir/(name+'.txt')).write_text(t)
 print(name,bar(t),flush=True)
 if details:print('PANEL', [a.split('"')[1] for a in t.splitlines() if 'static_text "' in a and (' 12' in a or ' 13' in a or 'mm3' in a or 'failed' in a) and 'offscreen' not in a][-14:],flush=True)
 return t
def save(v,name='save'):
 v.press('Save')
 t=v.wait(lambda t:'Saved ' in t or 'saved ' in t or 'nothing to save' in t.lower() or 'Could not save' in t,'saved '+name)
 look(v,name)
 if v.path.exists():shutil.copyfile(v.path,v.dir/(name+'-saved.solid'))
def key(v,k,**kwargs):v.rc('key','c='+k,*[f'{s}={a}' for s,a in kwargs.items()],'wait=1')
def prop(v,which='Extrude 1',name='prop'):
 t=v.ui()
 row=next((x for x in t.splitlines() if 'button "' +which+'"' in x),None)
 if row:
  v.press(which)
  t=v.wait(lambda t:('failed' in t.lower() or 'mm3' in t or 'volume unavailable' in t) and 'checking exact geometry' not in t and 'building' not in t.lower(), 'final result '+which)
 print('ROW',row,flush=True)
 return look(v,name,True)
def check(p,label,file,which='Extrude 1'):
 with ArcWindow(p,label,file) as v:
  look(v,'open');prop(v,which);save(v);print('EQUAL',label,file.read_bytes()==v.path.read_bytes(),flush=True)
