import sys, shutil, re, json; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=60
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/enclosure.orig.solid'
def names(path): return [i['name'] for i in json.load(open(path))['items']]
orig=names(src)
def run(tag, body):
    p=f'{S}/parts/p2b-{tag}.solid'; shutil.copy(src,p)
    w=W(B,p,f'{S}/runs/p2b-{tag}.log'); w.settle()
    log=body(w)
    w.press('Delete'); c=w.settle(15)[-1]
    btns=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if x.startswith('Delete ') or x=='Cancel']
    if 'Cancel' in btns: w.press('Cancel'); w.settle(10)
    w.save(); saved=names(p); w.quit()
    gone=[n for n in orig if n not in saved]
    print(f'[{tag}] {log} | Delete: {c[:140]} {btns} | rows gone from the file: {gone}')
def plane(exit):
    def f(w):
        w.key('Escape'); w.settle(5)
        w.press('Plane'); a=w.settle(10)[-1]
        w.point(0,0,shift=1); b=w.settle(10)[-1]
        if exit=='Escape': w.key('Escape')
        else: w.press(exit)
        c=w.settle(10)[-1]
        return f'Plane: {a[:60]} | shift-click: {b[:80]} | {exit}: {c[:80]}'
    return f
def edges(w):
    w.press('Fillet 1'); w.settle(10)
    btn=[x for x in re.findall(r'button "([^"]*)"', w.ui()) if 'Edges' in x]
    if btn: w.press(btn[0])
    a=w.settle(10)[-1]
    w.press('Hole 2'); b=w.settle(10)[-1]
    return f'Edges button {btn[:1]}: {a[:80]} | row Hole 2 pressed: {b[:80]}'
run('plane-escape', plane('Escape'))
#run('plane-cancel', plane('Cancel Plane'))
#run('edges-row', edges)
