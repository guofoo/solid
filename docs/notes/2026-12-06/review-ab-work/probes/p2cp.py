import sys, shutil, re, json; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/enclosure.orig.solid'
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
for exit in ['Escape','Measure','row Block','Undo']:
    tag=exit.replace(' ','_'); p=f'{S}/parts/p2cp-{tag}.solid'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p2cp-{tag}.log'); w.settle()
    w.press('Hole 2'); w.settle(10)
    w.press('Circular Pattern'); a=w.settle(15)[-1]
    if exit=='Escape': w.key('Escape')
    elif exit=='Measure': w.press('Measure')
    elif exit=='row Block': w.press('Extrude 1')
    else: w.press('Undo')
    b=w.settle()[-1]
    if exit=='Measure': w.key('Escape'); w.settle(10)
    sel=w.status()
    w.press('Delete'); c=w.settle(15)[-1]
    btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
    if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
    rows=w.rows(); w.save(); saved=names(p); w.quit()
    print(f'[{exit}] CP: {a[:90]} | after exit: {b[:110]} | before Delete: {sel[:60]} | Delete: {c[:120]} {btns} | rows {rows} | saved rows == original: {saved==orig}' + ('' if saved==orig else f' saved {saved}'))
