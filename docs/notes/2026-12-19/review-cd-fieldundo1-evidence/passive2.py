from extra import *
for mode in ['row','section','fillet','pattern','size','attached']:
 try:
    with window('passive-'+mode,FIX/('length.solid' if mode in ['row','size'] else 'hole.solid' if mode=='attached' else 'two.solid')) as w:
        w.resize(1360,1230);w.quiet()
        if mode in ['row','size']:
            w.row('Sketch 1');w.press('Edit Sketch');w.quiet()
        elif mode=='attached':w.row('Sketch 3')
        elif mode!='pattern':w.row('Box 1')
        pre=w.save('before')
        if mode=='row':
            w.press('Sketch Row');w.quiet();n=next(n for n in w.nodes() if n['path'].endswith('copy_grid'));w.rc('ui','act','node='+n['id'],'toggle','wait=1')
        if mode=='pattern':w.press('Linear Pattern');w.quiet();w.row('Box 1')
        if mode=='fillet':w.press('Fillet')
        if mode=='size':w.press('Line')
        if mode=='section':w.press('Section')
        w.quiet()
        for f in w.fields():
            k=f['path'].split('.')[-1]
            if not k.startswith(('section_', 'copy_', 'feature_pick_','sketch_size','pos_','rot_')):continue
            if mode!='attached' and k.startswith(('pos_','rot_')):continue
            vals=[]
            for way in ['focus','click']:
                if way=='click' and (k in ['section_plane','copy_direction'] or 'disabled' in f['states']):continue
                if way=='click':w.clickfield(k)
                else:w.rc('ui','act','node='+f['id'],'focus','wait=1')
                vals.append((way,focus(w,k)))
                if focus(w,k):
                    w.key('Tab');w.key('Tab','shift=1');vals.append(('back',focus(w,k)));w.key('Tab')
            print(mode,k,vals,'dirty',w.dirty(),'same',w.doc.read_bytes()==pre)
        print('final',mode,pre==w.save('after'),w.dirty())
        w.undo();w.quiet();print(mode,'undo',w.status())
 except Exception:traceback.print_exc()
