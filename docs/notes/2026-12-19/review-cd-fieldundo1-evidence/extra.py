from fu import *
def focus(w,k): return 'focused' in w.field(k)['states']
def boxes(w):
 w.row('Box 1'); w.save('pre');k='pos_x'
 w.clickfield(k);w.selall();w.key('ArrowRight');w.text('1');w.key('Backspace');print('erased',w.read(k))
 w.row('Box 2');w.clickfield(k);assert focus(w,k);w.undo();print('undo',w.read(k));w.key('ReturnKey');w.quiet()
 print('written',positions(w.save('post')))
def form(w,k,refusal=False):
 if k=='feature_pick_value':w.row('Box 1');w.press('Fillet');w.quiet()
 else:w.press('Linear Pattern');w.quiet();w.row('Box 1')
 print(w.status(),[(f['path'].split('.')[-1],f['value']) for f in w.fields()])
 w.clickfield(k);orig=w.read(k)
 if refusal:
    w.replace(k,'-1' if orig=='2' else '1');w.key('ReturnKey');w.quiet()
    print('refused',w.status(),focus(w,k),w.read(k));w.clickfield(k);w.undo();print('after',w.read(k));w.redo();print('redo',w.read(k))
    w.replace(k,orig)
 else:
    if orig=='2':
        w.replace(k,'3');w.key('Backspace');w.text('2')
    else:
        w.selall();w.key('ArrowLeft');w.text('1');w.key('Backspace')
    print('before leaving',w.read(k));w.clickfield('name' if orig=='2' else 'feature_pick_value');w.quiet();assert not focus(w,k)
    w.clickfield(k);assert focus(w,k);w.undo();print('undo',w.read(k))
    if orig=='2':w.undo();print('twice',w.read(k))
 w.key('ReturnKey');w.quiet();print('after return',w.status());print('file',[(i.get('fillet'),i.get('pattern')) for i in json.loads(w.save('post'))['items']])
def size(w):
 w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Line');w.quiet();w.click(650,450);w.quiet();print('line',w.status())
 k='sketch_size';w.clickfield(k);w.text('7');w.key('Backspace');print('erased',w.read(k));w.clickfield('name');w.quiet();assert not focus(w,k)
 w.clickfield(k);w.undo();print('undo',w.read(k));w.click(836,384);w.quiet();print(w.status());w.key('Escape');w.quiet();print(w.status())
 print('points',json.loads(w.save('post'))['items'][0]['sketch']['points'])
def empty(w):
 w.row('Box 1'); w.press('Sphere');w.quiet();print('sphere',w.status())
 k='name';w.clickfield(k);assert focus(w,k);w.undo();w.quiet();print('Z',w.read(k),w.status());w.redo();w.quiet();print('redo',w.read(k),w.status());print('saved',name_of(w.save('features')),len(json.loads(w.doc.read_bytes())['items']))
 w.undo();w.quiet();print('doc undo',w.status());w.redo();w.quiet();print('doc redo',w.status(),len(json.loads(w.save('after'))['items']))
def switch(w):
 w.row('Sketch 1');w.clickfield('name');w.replace('name','Widget');w.press('Edit Sketch');w.quiet();print('entered',w.read('name'),w.status())
 w.press('Length 1 =',True);w.quiet();k='param0';w.clickfield(k);w.replace(k,'17');w.type_field(k,'18',False);w.undo();print('undo',w.read(k));w.redo();print('redo',w.read(k));w.key('ReturnKey');w.quiet()
 b=w.save('changed');print('saved',dim_of(b),name_of(b))
if __name__=='__main__':
 for case in sys.argv[1:]:
    print(case)
    try:
        with window(case,FIX/('length.solid' if case in ('size','switch') else 'two.solid')) as w:
            if case.startswith(('fillet','count')):form(w,'feature_pick_value' if case.startswith('fillet') else 'feature_pick_count',case.endswith('ref'))
            else:globals()[case](w)
    except Exception:traceback.print_exc()
