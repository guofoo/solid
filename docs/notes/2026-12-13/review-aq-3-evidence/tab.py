exec((__import__('pathlib').Path(__file__).parent/'reader.py').read_text().split('if __name__')[0])
def make(platform,label,steps,begin=(0,0)):
 with ArcWindow(platform,label,r.parent/'blank.solid') as v:
  v.edit();v.press('Line');v.pos(*begin);status(v,'start')
  for i,step in enumerate(steps):
   print('DO',step,flush=True)
   if isinstance(step,str):v.field(0,step)
   elif step is None:v.rc('key','c=ReturnKey','wait=1')
   else:v.pos(*step)
   t=status(v,'step'+str(i))
   if 'Outline added' in t:break
  v.frame('attempt')
  if 'Outline added' not in t:return
  v.press('Finish Sketch');status(v,'finish')
  v.press('Save');v.wait(lambda t:'Saved ' in t,'save outline')
  shutil.copyfile(v.path,v.dir/'sketch.solid')
  print('POINTS',json.loads(v.path.read_text())['items'][0]['sketch']['points'],flush=True)
  built(v)
  return v.path
def cross(p,label,f):
 with ArcWindow(p,label,f) as v:
  t=status(v,'opening')
  if 'button "Extrude 1"' in t:
   v.press('Extrude 1');v.wait(lambda t:'failed' in t or ('mm3' in t and 'checking exact geometry' not in t and 'building' not in t.lower()),'end of feature')
   status(v,'feature');v.frame('feature')
   v.press('Save');v.wait(lambda t:'Saved ' in t,'save again');print('SAME',v.dir.name,f.read_bytes()==v.path.read_bytes())
if __name__=='__main__':
 cases={
 'tab':['50 0','20 90','10 0','0.000000005 90','10 180','9.999999995 90','50 180','30 270'],
 'double':['5 0','5 90','5 0','5 90','5 180','5 270','5 180','5 270'],
 'spike':['5 0','5 90','5 0','5 90','5 180','5 270','5 180','2 270','2 180','0.0000000005 270','2 0','2.9999999995 270'],
 'notch':['30 0','10 90','10 180','0.000000002 90','10 0','9.999999998 90','30 180','20 270'],
 }
 for k in sys.argv[1:]:
  for p,q in [('old','new'),('new','old')]:
   path=make(p,k,cases[k])
   if path:cross(q,'cross-'+k,path)
