from bv import *
with window('smoke', FIX/'angle.solid') as w:
    print(w.rc('help')[:3000])
    w.row('Circular Pattern 1')
    r.until(lambda:'48000 mm3' in str(w.nodes()),'48000')
    for f in w.fields(): print(f['path'].split('.')[-1], repr(f.get('value')))
    print(w.dump()[:40])
