import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/cutter-ui.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
for case in ['Escape','Cancel']:
    p=f'{S}/parts/p2p-{case}.solid'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p2p-{case}.log'); w.settle()
    w.key('Escape'); w.press('Top'); w.press('Fit'); w.settle(10)
    w.press('Plane'); a=w.settle(10)[-1]
    w.point(0,0,shift=1); b=w.settle(10)[-1]
    w.rc('grab',f'out={S}/runs/p2p-{case}-picked.png')
    cancels=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if 'Cancel' in x]
    if case=='Escape': w.key('Escape')
    else: w.press(cancels[0])
    c=w.settle(10)[-1]
    w.press('Delete'); d=w.settle(15)[-1]
    btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
    if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
    w.save(); saved=names(p); w.quit()
    print(f'[{case}] Plane: {a[:70]} | shift-click: {b[:120]} | cancel buttons {cancels} | after: {c[:80]} | Delete: {d[:160]} {btns} | gone from file: {[n for n in orig if n not in saved]}')
