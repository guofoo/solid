from fu import *
with window('probe-hole', FIX/'hole.solid') as w:
    w.row('Hole 1')
    for f in w.fields():
        print(f['path'].split('.')[-1], repr(f.get('value') or f.get('text')))
    print([n.get('text') for n in w.texts() if 'property' in n['path']][:40])
with window('probe-length', FIX/'length.solid') as w:
    w.row('Sketch 1'); w.press('Edit Sketch'); w.quiet(); w.press('Length 1 =', True); w.quiet()
    for f in w.fields():
        print(f['path'].split('.')[-1], repr(f.get('value') or f.get('text')))
