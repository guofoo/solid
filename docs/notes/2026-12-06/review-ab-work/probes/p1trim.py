import sys; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
import shutil
B=sys.argv[1]; tag=sys.argv[2]
p=f'{S}/parts/p1t-{tag}.solid'; shutil.copy(f'{S}/parts/partial-author.solid',p)
w=W(B,p,f'{S}/runs/p1t-{tag}.log'); w.settle()
print('ROWS', w.rows())
def step(name, f):
    f(); print(f'-- {name}:', ' >> '.join(w.settle()))
step('Sketch Front', lambda: w.press('Sketch Front'))
def circ():
    w.press('Circle'); w.point(0,0); w.field(0,'40',enter=True)
step('Circle d40', circ)
def line():
    w.press('Line'); w.point(-40,0); w.point(40,0); w.key('Escape')
step('Line across', line)
def trim():
    w.press('Trim'); w.point(0,20)
step('Trim top arc', trim)
step('Undo', lambda: w.press('Undo'))
step('Redo', lambda: w.press('Redo'))
step('Trim again (still armed?) lower line end', lambda: w.point(-30,0))
step('Delete while Trim armed', lambda: w.press('Delete'))
step('Escape', lambda: w.key('Escape'))
def delcurve():
    w.point(0,-20); w.press('Delete')
step('Select lower arc, Delete', delcurve)
step('Undo', lambda: w.press('Undo'))
step('Finish', lambda: w.press('Finish') if 'button "Finish"' in w.ui() else w.press('Finish Sketch'))
print('ROWS', w.rows()); print('VOL', w.volume())
w.save(f'{S}/parts/p1t-{tag}-saved.solid')
w.quit()
