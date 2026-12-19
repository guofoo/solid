from extra import *
def go(fix,setup):
 with window('no-'+fix,FIX/(fix+'.solid')) as w:
    setup(w);b=w.save('initial')
    keys=[f['path'].split('.')[-1] for f in w.fields() if 'editable' in f['states'] and 'offscreen' not in f['states'] and 'disabled' not in f['states']]
    print(fix,keys)
    for k in keys:
        if not any(f['path'].endswith('.'+k) for f in w.fields()):print('hidden',k);continue
        for how in ['click','focus']:
            if how=='click':w.clickfield(k)
            else:w.rc('ui','act','node='+w.field(k)['id'],'focus','wait=1')
            if not focus(w,k):print('miss',k,how);continue
            w.key('Tab');w.key('Tab','shift=1')
            if not focus(w,k):print('tabback miss',k,how)
            w.key('Tab');assert not w.dirty() and b==w.doc.read_bytes()
    print('unchanged',b==w.save('end'));w.undo();w.quiet();print('undo',w.status(),w.dirty())
for fix,s in [('two',row_setup('Box 1')),('angle',row_setup('Circular Pattern 1')),('length',sketch_setup('Length 1 =')),('hole',row_setup('Sketch 3'))]:
 try:go(fix,s)
 except Exception:traceback.print_exc()
