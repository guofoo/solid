"""Review R fifth read: open, read and save each file on one build; print labels, status, volume, bytes."""
from mw import *
import shutil, sys, hashlib, json, re
FILES=sys.argv[1:]
def h(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:12]
for f in FILES:
    name=Path(f).name.replace('.solid-fillet2','')
    if not name.endswith('.solid'): name+='.solid'
    tag='u-'+name[:-6]; p=WORK/(tag+'.solid'); WORK.mkdir(parents=True,exist_ok=True); shutil.copy(f,p); orig=h(p)
    res=dict(file=name)
    try:
        with opened(p,tag) as w:
            w.settled()
            d=json.loads(p.read_text()); last=d['items'][-1]['name']
            res['label']=w.pressp(last); w.settled()
            def done():
                t=w.ui(); s=w.status() or ''
                if 'Checking' in s or 'Building' in s or 'checking' in t or 'rechecking' in t: return None
                m=re.search(r'"[^"]*?(about )?([0-9.]+) mm3"',t)
                return m.group(0) if m else ('none' if 'failed' in (res['label'] or '') else None)
            res['volume']=w.until('final',done)
            w.settled(); w.key('Escape'); w.settled(); res['label']=w.pressp(last); w.settled()
            try: w.until('label settles',lambda:'(checking)' not in ' '.join(w.buttons()))
            except AssertionError: pass
            res['label2']=[b for b in w.buttons() if b.startswith(last)]
            res['status']=(w.status() or '')[:300]
            res['rows']=[b for b in w.buttons() if any(b.startswith(i['name']) for i in d['items'])]
            w.save(); res['bytes']=h(p); res['same']=res['bytes']==orig; res['version']=json.loads(p.read_text())['version']
            shutil.copy(p, WORK/(tag+'-saved.json'))
            w.key('Escape')
    except Exception as e: res['error']=repr(e)[:300]
    print('SWU',json.dumps(res),flush=True)
