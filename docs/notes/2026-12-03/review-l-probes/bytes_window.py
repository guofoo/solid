from window_common import *
import shutil
for name in ['widened-filleted','clamp24']:
    src=o/(name+'.solid');dest=o/(name+'-bytes.solid');shutil.copy2(src,dest);before=dest.read_bytes()
    with opened(dest,name+'-bytes') as w:
        row=w.until('feature row',lambda:(lambda m:m[1] if m else None)(re.search(r'button "((?:Fillet|Chamfer) 1[^"]*)"',w.rc('ui'))))
        w.press(row)
        w.until('exact body',lambda:(lambda u:u if 'checking exact geometry' not in u and re.search(r'volume \d',u) else None)(w.rc('ui')))
        a=w.save();print(name,'open+save same bytes',a==before,flush=True)
        w.press(row);w.press('Edges')
        w.until('edges on exact',lambda:(lambda u:u if re.search(r'1: 2 edges\. Click',u) else None)(w.rc('ui')))
        w.press('Finish')
        u=w.until('finish answered',lambda:(lambda u:u if 'button "Cancel Edges"' not in u else None)(w.rc('ui')))
        print(name,'finish status',[x.strip()[:140] for x in u.splitlines() if '11,969' in x],flush=True)
        b=w.save();print(name,'edges+finish+save same bytes',b==before,flush=True)
        if b!=before:
            import difflib;print('\n'.join(list(difflib.unified_diff(before.decode().splitlines(),b.decode().splitlines(),lineterm=''))[:30]))
