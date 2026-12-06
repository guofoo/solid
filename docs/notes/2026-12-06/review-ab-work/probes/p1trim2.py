import sys; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
import shutil
B=sys.argv[1]; tag=sys.argv[2]; src=sys.argv[3]
p=f'{S}/parts/p1u-{tag}.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p1u-{tag}.log'); print('OPEN', ' >> '.join(w.settle()))
print('ROWS', w.rows())
def step(name, f):
    f(); print(f'-- {name}:', ' >> '.join(w.settle()))
step('Sketch Front', lambda: w.press('Sketch Front'))
def rect():
    w.press('Rectangle'); w.point(-48,-32); w.point(48,32)
step('Rectangle', rect)
def circ():
    w.press('Circle'); w.point(48,0); w.field(0,'24',enter=True)
step('Circle d24 at (48,0)', circ)
def trim():
    w.press('Trim'); w.point(36,0)
step('Trim inside arc', trim)
step('Undo', lambda: w.press('Undo'))
step('Redo', lambda: w.press('Redo'))
step('Trim the wall piece', lambda: w.point(48,0))
step('Delete while Trim armed (nothing picked)', lambda: w.press('Delete'))
step('Escape', lambda: w.key('Escape'))
def fin():
    w.press('Finish') if 'button "Finish"' in w.ui() else w.press('Finish Sketch')
step('Finish', fin)
print('ROWS', w.rows()); print('VOL', w.volume())
w.save(f'{S}/parts/p1u-{tag}-saved.solid')
w.quit()
