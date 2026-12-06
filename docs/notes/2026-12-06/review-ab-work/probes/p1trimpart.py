import sys, shutil, re, json, subprocess; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
import w as wm; wm.HANG=180
from w import W, S
B=sys.argv[1]; src=f'{S}/parts/p3/terrace-command.solid'
print('# head', subprocess.run(['git','-C','/Users/edwardtan/git/solid-new/.worktrees/v016','rev-parse','--short','HEAD'],capture_output=True,text=True).stdout.strip())
p=f'{S}/parts/p1tp.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p1tp.log'); w.settle()
print('ROWS', w.rows(), 'VOL', w.volume())
w.save(f'{S}/parts/p1tp-before.solid')
def step(name,f):
    f(); print(f'-- {name}:', ' >> '.join(s[:200] for s in w.settle()))
step('select Sketch 1', lambda: w.press('Sketch 1'))
step('Edit Sketch', lambda: w.press('Edit Sketch'))
w.rc('grab',f'out={S}/runs/p1tp-edit.png')
def circ(): w.press('Circle'); w.point(0,-30); w.field(0,'40',enter=True)
step('Circle', circ)
def line(): w.press('Line'); w.point(-60,-30); w.point(60,-30); w.key('Escape')
step('Line', line)
w.rc('grab',f'out={S}/runs/p1tp-drawn.png')
def trim(): w.press('Trim'); w.point(-30.3,0.6)
step('Trim', trim)
step('Escape', lambda: w.key('Escape'))
def fin(): w.press('Finish') if 'button "Finish"' in w.ui() else w.press('Finish Sketch')
step('Finish', fin)
print('ROWS', w.rows(), 'VOL', w.volume())
w.rc('grab',f'out={S}/runs/p1tp-finished.png')
w.save(f'{S}/parts/p1tp-after.solid')
w.press('Undo'); print('-- Undo (of Finish/trim):', ' >> '.join(x[:200] for x in w.settle()))
w.press('Redo'); print('-- Redo:', ' >> '.join(x[:200] for x in w.settle()))
n=0
while 'Nothing to undo' not in w.status() and n<12:
    w.press('Undo'); w.settle(10); n+=1
    w.save(f'{S}/parts/p1tp-undo{n}.solid'); print('   undo',n,w.rows()[-2:])
    if open(f'{S}/parts/p1tp-undo{n}.solid','rb').read()==open(f'{S}/parts/p1tp-before.solid','rb').read(): print('bytes before reached after', n, 'Undo'); break
else: print('bytes before NOT reached; undos', n, w.status())
print('ROWS', w.rows(), 'VOL', w.volume()); w.quit()
