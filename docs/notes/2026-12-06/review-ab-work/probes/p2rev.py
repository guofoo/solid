import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/revolve.orig.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src); print('orig', orig)
for tool in ['Revolve','Revolve Cut']:
  for exit in ['Escape','Extrude','Undo']:
    tag=f"{tool.replace(' ','')}-{exit}"; p=f'{S}/parts/p2r-{tag}.solid'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p2r-{tag}.log'); o=w.settle()[-1]
    w.key('Escape'); w.settle(5)
    w.press(tool); a0=w.settle(10)[-1]
    w.press('Sketch 1'); a=a0[:40]+' / pick: '+w.settle(10)[-1]
    if exit=='Escape': w.key('Escape')
    else: w.press(exit)
    b=w.settle(10)[-1]
    w.press('Delete'); d=w.settle(15)[-1]
    btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
    if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
    rows=w.rows(); w.save(); saved=names(p); w.quit()
    print(f'[{tag}] open: {o[:50]} | {tool}: {a[:90]} | {exit}: {b[:110]} | Delete: {d[:140]} {btns} | rows {rows} | file {saved}')
