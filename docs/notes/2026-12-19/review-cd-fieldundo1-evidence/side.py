from extra import *
with window("no-name",FIX/'hole.solid') as w:
 w.resize(1400,1260);w.row('Sketch 3');b=w.save('start');w.clickfield('name');w.key('Tab');w.key('Tab');k='pos_x';assert focus(w,k)
 w.replace(k,'55');print('55',w.read(k),w.dirty());w.key('Tab');w.key('Tab','shift=1');print('back',focus(w,k),w.read(k));w.undo();print('Z',w.read(k));w.redo();print('R',w.read(k));w.key('ReturnKey');w.quiet();print('returned',w.read(k),w.dirty(),w.status());print('saved',b==w.save('after'))
with window("prior-valid",FIX/'two.solid') as w:
 w.press('Linear Pattern');w.quiet();w.row('Box 1');k='feature_pick_count';w.clickfield(k);w.replace(k,'14');w.selall();w.key('ArrowRight');w.key('Backspace');print('refuse',w.read(k));w.key('ReturnKey');w.quiet();print('now',w.read(k),focus(w,k),w.status());w.clickfield(k);w.undo();print('Z',w.read(k));w.key('ReturnKey');w.quiet();print('result',w.status(),w.dirty());print('file', [i.get('pattern') for i in json.loads(w.doc.read_bytes() if not w.dirty() else w.save('after'))['items']])
