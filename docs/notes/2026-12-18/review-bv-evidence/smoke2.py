from bv import *
import json
with window('smoke2', FIX/'angle.solid') as w:
    h=w.rc('help')
    for line in h.splitlines():
        try: d=json.loads(line)
        except Exception: continue
        if d.get('cmd') in ('key','text','ui','ime','paste','clipboard','type','act','resize','find','focus') or 'ime' in str(d.get('args','')).lower() or 'clip' in line.lower() or 'compos' in line.lower():
            print(line)
