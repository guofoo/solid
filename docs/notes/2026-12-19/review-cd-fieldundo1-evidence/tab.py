from extra import *
with window("disabled",FIX/"hole.solid",1400) as w:
 w.resize(1400,1260);w.row('Sketch 3');w.quiet()
 print([(f['path'].split('.')[-1],f['states'],f['bounds']) for f in w.fields()]);w.clickfield('name')
 for j in range(12):
    w.key('Tab');print([n['path'] for n in w.nodes() if 'focused' in n['states']])
with window("retry",FIX/"angle.solid") as w:
 w.resize(1500,1250);w.row('Circular Pattern 1');b=w.save('before')
 for f in w.fields():
    k=f['path'].split('.')[-1];print(k,f['bounds'],f['states'])
    if 'disabled' in f['states'] or 'offscreen' in f['states']:continue
    w.clickfield(k);print('focus',focus(w,k))
    w.key('Tab');w.key('Tab','shift=1');print('back',focus(w,k));w.key('Tab')
 print('end',w.dirty(),b==w.doc.read_bytes(),b==w.save('end'));w.undo();print(w.status())
