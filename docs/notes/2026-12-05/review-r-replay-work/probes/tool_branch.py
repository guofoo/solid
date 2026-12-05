"""Pick faces made by a finishing feature on the Boolean tool of a part."""
from design import *
from skew import show
from stl_sections import triangles,sections
def fixture_for(t):
    g=json.loads((WORK/'lever.solid').read_text())['items']
    # The cube is centered so the common underside rebate and both boss bores are visible.
    return fixture(t,g+[box(8,'Casting',76,12,40,(0,6,0)),item(9,'Machine with lever',combine=dict(mode='cut',inputs=[8,7]))])
def case(ex):
    t='tool-branch-'+ex;p=fixture_for(t)
    with opened(p,t) as w:
        print('BUILT',t,show(w,'Machine with lever'));w.key('Escape');w.press('Bottom');w.press('Fit')
        # Bottom looks towards +Y. The long filleted wall is slightly inside the web's outer z=12 size.
        if ex=='flat':
            point(w,0.,0.,(76,12,40));print('PICK',t,w.status())
        elif ex=='boss':
            w.press('Top');point(w,-18.,0.,(76,12,40));print('PICK',t,w.status())
        else:
            for z in (11.55,11.3,11.75,-11.55):
                point(w,1.25,z,(76,12,40));print('PICK',t,z,w.status())
                if 'fillet' in (w.status() or '').lower():break
        print('PICKED',t,four(w,t+'-picked'))
        if ex in ('tool','tool-row','tool-empty'):
            w.key('Escape');w.press('Linear Pattern')
            point(w,1.25,11.55,(76,12,40));print('TOOL PICK',t,four(w,t+'-tool'))
            if ex=='tool':w.key('Escape')
            elif ex=='tool-row':row(w,'Casting')
            else:empty(w)
        print('PRE DELETE',t,four(w,t+'-before'))
        w.press('Delete');print('DELETE',t,w.status(),[b for b in w.buttons() if b.startswith('Delete ') or b=='Cancel'])
        if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()):w.press('Cancel')
        d=saved(w);print('END',t,[i['name'] for i in d['items']])
if __name__=='__main__':
    for ex in ('round','flat','boss','tool','tool-row','tool-empty'):wrap(case,ex)

