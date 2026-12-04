from window_common import *
import shutil
def lines(u):return [x.strip() for x in u.splitlines() if 'edge' in x and ('Chamfer 1' in x or 'lost' in x or 'Checking' in x)][:6]
def vol(u):return [x.strip() for x in u.splitlines() if 'olume' in x][:3]
for name in ['clamp24']:
    src=o/(name+'.solid');dest=o/(name+'-w.solid');shutil.copy2(src,dest)
    with opened(dest,name) as w:
        u=w.until('chamfer row',lambda:(lambda u:u if re.search(r'button "Chamfer 1[^"]*"',u) else None)(w.rc('ui')))
        row=re.search(r'button "(Chamfer 1[^"]*)"',u)[1];print('ROW',row,flush=True)
        w.press(row)
        u=w.until('exact volume of the chamfer',lambda:(lambda u:u if 'checking exact geometry' not in u and re.search(r'38,?310\.\d',u) else None)(w.rc('ui')))
        print('VOL',vol(u),flush=True)
        w.press('Edges')
        seen=[]
        def settled():
            u=w.rc('ui');l=lines(u)
            if l and l not in seen: seen.append(l)
            return u if any('2 edges' in x for x in l) and not any('Checking' in x for x in l) else None
        u=w.until('Edges on the exact body',settled)
        print('SEEN',seen,flush=True)
        print('LOST-ANYWHERE', 'lost' in u, 'TAKEAWAY-BUTTON', 'button "Take Away Lost"' in u,flush=True)
        w.press('Cancel Edges')
        w.frame(name+'-after')
