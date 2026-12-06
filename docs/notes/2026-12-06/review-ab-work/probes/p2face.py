import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/cutter-ui.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
def lit(w):
    return [m for m in re.findall(r'button "([^"]*)"[^\n]*', w.ui()) ]
for case in ['face','face-menu-none']:
    p=f'{S}/parts/p2f-{case}.solid'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p2f-{case}.log'); w.settle()
    w.key('Escape'); w.press('Top'); w.press('Fit'); w.settle(10)
    w.rc('grab',f'out={S}/runs/p2f-{case}-before.png')
    w.point(0,0); sel=w.settle(10)[-1]
    props=[t for t in re.findall(r'text_field ="([^"]*)"', w.ui())][:2]
    w.press('Delete'); after=w.settle(15)[-1]
    btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
    if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
    w.save(); saved=names(p); w.quit()
    print(f'[{case}] click: {sel} | Properties fields {props} | Delete: {after[:200]} {btns} | gone from the file: {[n for n in orig if n not in saved]}')
    break
