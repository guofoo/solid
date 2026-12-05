from design import *
from skew import show
from copy import deepcopy
def tree(w):return [b for b in w.buttons() if re.search(r' [1-9][0-9]*(?: \(|$)',b) and not b.startswith(('Delete ','New ','Move ','Part '))]
def same(a,b): return [(x['id'],x['name'],x) for x in a['items']]==[(x['id'],x['name'],x) for x in b['items']]
def run(part,target,choice,root):
    t=f'delhist-{part}-{target.replace(" ","")}-{choice}';p=open_stage(t,part)
    with opened(p,t) as w:
        print('BEFORE',t,show(w,root));baseline=w.save();w.pressp(target);w.press('Delete');q=[b for b in w.buttons() if b.startswith('Delete ')]
        print('ASKED',t,w.status(),q)
        if q:
            if choice=='cancel':w.press('Cancel')
            elif choice=='only':
                names=[b for b in q if b.endswith(' only')]
                if not names:w.press('Cancel');print('NOT OFFERED',t);return
                w.press(names[0])
            else:w.press(next(b for b in q if not b.endswith(' only')))
        result=w.status();changed=w.save();gone=[x['name'] for x in baseline['items'] if x['id'] not in {y['id'] for y in changed['items']}];print('GONE',t,result,gone,'ROWS',tree(w))
        if same(baseline,changed):print('UNCHANGED',t);return
        rem=[i['name'] for i in changed['items']];last=rem[-1] if rem else None
        if last:print('RESULT',t,last,show(w,last),w.texts('failed','waiting','copies cut','volume','showing'))
        w.press('Undo');undo=w.save();print('UNDO',t,same(baseline,undo),show(w,root));assert same(baseline,undo)
        w.press('Redo');redo=w.save();print('REDO',t,same(changed,redo));assert same(changed,redo)
    if last:
        with opened(p,t+'-reopened') as w:print('REOPEN',t,last,show(w,last),tree(w))
if __name__=='__main__':
    for part,target,root in [('lever','Fillet 1','Fillet 1'),('lever','Mirror 2','Fillet 1'),('lever','Mirror 1','Fillet 1'),('block','Cut 1','Linear Pattern 1'),('bushing','Linear Pattern 1','Circular Pattern 1')]:
        if part=='bushing':target='Cut 1'
        for choice in ('only','all','cancel') if target not in ('Fillet 1','Mirror 2') else ['only']:wrap(run,part,target,choice,root)

