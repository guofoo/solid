from bv import *
with window('dbg2', FIX/'x12.solid') as w:
    w.row('Box 1'); w.save('start')
    w.clickfield('pos_y'); w.replace('pos_y','5'); w.key('ReturnKey'); w.quiet()
    w.clickfield('pos_x'); w.quiet()
    print(w.rc('close')); w.quiet()
    print([(b['id'],b.get('name'),b['path'][-50:],b['bounds']) for b in w.buttons() if 'object_list' not in b['path']][-12:])
    print(w.status())
    print(w.rc('status'))
    w.frame('prompt')
    for b in w.buttons():
        if b.get('name') in ('Cancel',): w.rc('ui','act',f'node={b["id"]}','press','wait=1')
    w.quiet(); print(w.status())
    w.press('Undo'); w.quiet(); w.save('end')
