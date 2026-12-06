import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/clamp.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
p=f'{S}/parts/p2s.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p2s.log'); w.settle(); print('VOL0', w.volume())
w.press('Extrude 1'); w.settle(10)
fields=re.findall(r'#([0-9a-f]+) text_field ="([^"]*)"', w.ui()); print('fields', fields[:6])
idx=[i for i,(n,v) in enumerate(fields) if v in ('36','36.0')][0]
w.field(idx,'37',enter=True)
busy1=w.busy(); w.field(idx,'39',enter=True); busy2=w.busy()
print('busy when 39 typed:', busy1, busy2, '| status', w.status()[:150])
seq=w.settle(); print('SETTLED', ' >> '.join(s[:120] for s in seq))
w.save(f'{S}/parts/p2s-saved.solid')
h=[i['extrude']['height'] for i in json.load(open(p))['items'] if i['name']=='Extrude 1']; print('file Extrude 1 height', h)
print('VOL', w.volume()); w.quit()
q=f'{S}/parts/p2s-reopen.solid'; shutil.copy(f'{S}/parts/p2s-saved.solid',q)
w=W(B,q,f'{S}/runs/p2s-reopen.log'); seq=w.settle(); print('REOPEN', seq[-1][:150], 'VOL', w.volume()); w.quit()
