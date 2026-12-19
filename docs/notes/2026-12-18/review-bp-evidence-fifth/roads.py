from begin import *
def have(w,v):
 w.read()
 return any(b==v or b.startswith(v+' (') for b in w.names)
def readpick(path):return data(path)['items'][-1]['pick_names'][-1]
def roads():
 with win(E/'rename/saved.solid','roads') as w:
  change(w,'Box 1','Base plate')
  change(w,'Hole 1','Ports')
  w.focus(ch,'current')
  def snap():
   for p in (w.home/'data').rglob('document.solid'):
    if b'"Ports"' in p.read_bytes():
     (w.home/'recovery.solid').write_bytes(p.read_bytes());return True
  w.wait('recovery copy with new name',snap)
  w.show('recovery')
  print('RECOVERY',readpick(w.home/'recovery.solid'))
  ino=w.path.stat().st_ino;w.rc('key','c=KeyS','logo=1','wait=1')
  w.wait('cmd-s published',lambda:w.path.stat().st_ino!=ino)
  (w.home/'key.solid').write_bytes(w.path.read_bytes());w.show('key')
  print('CMD',readpick(w.path))
  for name in ['Undo','Redo']:
   w.press(name);w.focus(ch,name);write_end(w,name)
  change(w,'Ports','Sockets');w.focus(ch,'conflict')
  w.path.write_bytes(w.path.read_bytes()+b'\n')
  w.press('Save');w.wait('offered overwrite',lambda:'Overwrite' in w.names);w.show('offered')
  ino=w.path.stat().st_ino;w.press('Overwrite');w.wait('overwrite published',lambda:w.path.stat().st_ino!=ino)
  (w.home/'overwrite.solid').write_bytes(w.path.read_bytes());w.show('overwritten');print('OVERWRITE',readpick(w.path))
 for n in ['recovery','key','Undo','Redo','overwrite']:checkback(E/'roads'/(n+'.solid'),'roads-'+n,ch)
def stale(case):
 lab='stale-'+case
 with win(fourth/('prior-main-'+case)/'saved.solid',lab) as w:
  w.focus(ch,'before');z=w.write('saved')
 checkback(z,lab,ch)
def mixed(tree):
 lab='mixed-'+tree
 src=E/('prior-'+tree+'-inner-older')/'saved.solid'
 with win(src,lab) as w:
  for m in ['start','renamed','removed','Undo','Redo']:
   if m=='renamed':change(w,'Live rails','Inner tracks')
   if m=='removed':w.press('Inner tracks','Remove Feature')
   if m in ['Undo','Redo']:w.press(m)
   w.focus('Bevel',m);z=write_end(w,m)
 checkback(z,lab,'Bevel')
def rim():
 with win(base/'drawings/rim-after.solid','rim') as w:
  change(w,'Box 1','Plate');change(w,'Hole 1','Ports');w.focus('Sketch 1','focus')
  w.press('Edit Sketch');w.stable();w.show('edit')
  print('RIM',[t for t in w.txt+w.names if any(k in t for k in ['Distance','Point 1','9 mm','Locating'])])
  z=w.write('saved')
 for tree in ['main','tag']:
  with win(z,'rim-'+tree,codes[tree]) as w:
   w.focus('Sketch 1','focus');v=w.write('older');w.press('Edit Sketch');w.stable();w.show('edit')
  with win(v,'rim-back-'+tree) as w:
   w.focus('Sketch 1','focus');w.press('Edit Sketch');w.stable();w.show('edit');q=w.write('second');print('RIM returned',tree,v.read_bytes()==q.read_bytes())
def free(tree,case):
 src=fourth/('old-'+tree+'-'+case)/'saved.solid'
 assert b'removed_repeats' not in src.read_bytes()
 for version in [tree,'head']:
  lab='free-'+tree+'-'+case+'-'+version
  with win(src,lab,codes[version]) as w:
   w.focus('Edge break','before');s=w.write('unchanged');print('untouched',lab,src.read_bytes()==s.read_bytes())
   change(w,'Edge break','New bevel');w.focus('New bevel','after');z=w.write('edited')
   if version==tree:ref=z.read_bytes()
   else:print('edited equal',lab,ref==z.read_bytes())
if __name__=='__main__':
 for task in sys.argv[1:]:
  cmd,*args=task.split(',')
  try:globals()[cmd](*args)
  except Exception:traceback.print_exc()
