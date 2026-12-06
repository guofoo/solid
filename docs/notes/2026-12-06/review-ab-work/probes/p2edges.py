import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/enclosure.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
p=f'{S}/parts/p2e.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p2e.log'); w.settle()
w.press('Fillet 1'); w.settle(10)
eb=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if 'dge' in x]
print('edge buttons', eb)
w.press('Edges'); a=w.settle(10)[-1]
w.press('Hole 2'); b=w.settle(10)[-1]
lit=re.findall(r'text_field ="([^"]*)"', w.ui())[:1]
w.press('Delete'); d=w.settle(15)[-1]
btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
w.save(); saved=names(p); w.quit()
print(f'Edges: {a[:100]} | Hole 2 pressed: {b[:80]} | Name field {lit} | Delete: {d[:160]} {btns} | gone from file: {[n for n in orig if n not in saved]}')
