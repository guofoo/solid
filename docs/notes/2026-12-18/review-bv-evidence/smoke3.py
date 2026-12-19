from bv import *
import json
with window('smoke3', FIX/'angle.solid') as w:
    h=w.rc('help')
    cmds=[]
    for line in h.splitlines():
        try: d=json.loads(line)
        except Exception: continue
        if 'cmd' in d: cmds.append(d['cmd'])
        if 'close' in line.lower() or 'window' in d.get('cmd',''): print(line)
    print(cmds)
