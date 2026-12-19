from extra import *
with window('countersink',Path(os.environ['R'])/'crates/model/tests/fixtures/m4-countersink-v0.30.6.solid') as w:
 w.resize(1360,1220);w.quiet()
 row=next(n['name'] for n in w.buttons() if 'object_list' in n['path'] and 'Hole' in n['name']);w.row(row)
 b=w.save('initial');print(row,[(f['path'].split('.')[-1],f['value']) for f in w.fields()])
 for k in ['param6','param7']:
    w.clickfield(k);print('focus',k,focus(w,k));w.key('Tab');w.key('Tab','shift=1');print('back',focus(w,k))
    w.rc('ui','act','node='+w.field(k)['id'],'focus','wait=1');print('a11y',focus(w,k));w.key('Tab')
 print('same',w.dirty(),b==w.doc.read_bytes(),b==w.save('second'));w.undo();print(w.status())
 for k in ['param6','param7']:
    w.clickfield(k);w.replace(k,'19');w.undo();print('Z',w.read(k));w.redo();print('R',w.read(k));w.undo()
 print('end',b==w.save('third'))
