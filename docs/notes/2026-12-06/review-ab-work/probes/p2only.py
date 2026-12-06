import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/plate8.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
p=f'{S}/parts/p2o.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p2o.log'); w.settle()
print('ROWS', w.rows(), 'VOL', w.volume())
w.press('Union 1'); w.settle(10); w.press('Delete'); q=w.settle(15)[-1]
btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
print('ASK', q[:300], btns)
only=[b for b in btns if 'only' in b]
w.press(only[0]); seq=w.settle()
print('AFTER', ' >> '.join(s[:250] for s in seq))
print('ROWS', w.rows(), 'VOL', w.volume())
w.save(f'{S}/parts/p2o-after.solid'); saved=names(p); w.quit()
print('gone from file', [n for n in orig if n not in saved])
q=f'{S}/parts/p2o-reopen.solid'; shutil.copy(f'{S}/parts/p2o-after.solid',q)
w=W(B,q,f'{S}/runs/p2o-reopen.log'); seq=w.settle(); print('REOPEN', seq[-1][:300]); print('ROWS', w.rows(), 'VOL', w.volume()); w.quit()
