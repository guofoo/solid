import sys, shutil, re; sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes')
from w import W, S
B=sys.argv[1]; src=sys.argv[2]; tag=sys.argv[3]; targets=sys.argv[4:]
p=f'{S}/parts/p1d-{tag}.solid'; shutil.copy(src,p)
w=W(B,p,f'{S}/runs/p1d-{tag}.log'); w.settle()
print('ROWS', w.rows(), 'VOL', w.volume())
def bar():
    return [b for b in re.findall(r'button "([^"]*)"', w.ui()) if b.startswith('Delete') and b!='Delete' or b=='Cancel']
for row in targets:
    w.press(row); w.settle(10); w.press('Delete'); seq=w.settle(15)
    buttons=bar(); print(f'== {row}: asked: {seq[-1][:200]} | buttons {buttons}')
    choices=[b for b in buttons if b!='Cancel'] or [None]
    for b in choices:
        if b is None:
            print('   (no question) rows', w.rows(), 'vol', w.volume()); w.press('Undo'); w.settle(); continue
        w.press(b); seq=w.settle()
        print(f'   [{b}] -> {seq[-1][:220]}'); print('      rows', w.rows(), 'vol', w.volume())
        w.press('Undo'); w.settle()
        if b!=choices[-1]:
            w.press(row); w.settle(10); w.press('Delete'); w.settle(15)
    print('   after undo rows', w.rows(), 'vol', w.volume())
w.quit()
