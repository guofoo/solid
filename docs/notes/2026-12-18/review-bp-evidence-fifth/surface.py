from reversefocus import *
with win(E/'made/before.solid','surface') as w:
 w.press('Mirror 1','Remove Feature');w.wait('removed',lambda:'Sketch 1 (failed)' in w.names)
 focus(w,'gone')
 def snapshot():
  for p in (w.home/'data').rglob('document.solid'):
   if b'removed_repeats' in p.read_bytes():
    (w.home/'recovery.solid').write_bytes(p.read_bytes());return True
 w.wait('working copy of removal',snapshot)
 focus(w,'asked')
 ino=w.path.stat().st_ino;w.rc('key','c=KeyS','logo=1','wait=1');w.wait('shortcut saved',lambda:w.path.stat().st_ino!=ino)
 (w.home/'key.solid').write_bytes(w.path.read_bytes());w.show('key')
 change(w,'Box 1','Plate');focus(w,'renamed')
 w.path.write_bytes(w.path.read_bytes()+b'\n');w.press('Save');w.wait('offer',lambda:'Overwrite' in w.names)
 ino=w.path.stat().st_ino;w.press('Overwrite');w.wait('overwrite',lambda:w.path.stat().st_ino!=ino)
 (w.home/'overwrite.solid').write_bytes(w.path.read_bytes());w.show('overwritten')
 for tag in ['key','recovery','overwrite']:
  p=w.home/(tag+'.solid');print('FILE',tag,readpick(p))
