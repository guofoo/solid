from pathlib import Path
import os,sys,shutil
out=Path(os.environ['O'])/'i3window';sys.argv=[sys.argv[0],str(Path.cwd()),str(out)]
body=Path('demos/lib/v034-revolve-cut.py').read_text().split('shaft =')[0]
exec(compile(body,'release window helpers','exec'))
path=out/'redo-test.solid';shutil.copy2(out/'turn-shaft.solid',path)
full=40*math.pi*144;removed=4*math.pi*(144-81)
with opened(path,'redo-groove') as w:
 selected(w,'Cut 1');exact_volume(w,full-removed);w.enter(1,'90');w.expect('Angle 90 degrees');exact_volume(w,full-removed/4);w.press('Save');w.expect('Saved '+str(path));after=path.read_bytes()
 w.press('Undo');w.field(1,'360');exact_volume(w,full-removed);print('UNDO GROOVE',full-removed,flush=True)
 w.press('Redo');w.field(1,'90');exact_volume(w,full-removed/4);w.press('Save');w.expect('Saved '+str(path));print('REDO GROOVE',full-removed/4,'same saved bytes',path.read_bytes()==after,flush=True)
